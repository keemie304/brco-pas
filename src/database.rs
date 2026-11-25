use pdf_inspector::structure_tree::StructRole::P;
use rusqlite::{Connection, Error::InvalidQuery, Result, TransactionBehavior, params};
use crate::models::{CreditProposal, RequestType, Submission, SubmissionStatus, SubmittedProposal, VerificationStatus};

pub fn initialise_database(filepath: &str) -> Result<Connection> {
  let conn = Connection::open(filepath)?;

  conn.execute_batch("PRAGMA foreign_keys=ON")?;

  conn.execute_batch(
    "CREATE TABLE IF NOT EXISTS CreditProposal (
    credit_proposal_id TEXT PRIMARY KEY,
    customer_cif TEXT NOT NULL,
    customer_name TEXT NOT NULL,
    ao_name TEXT NOT NULL,
    ao_code TEXT NOT NULL
    
    );

    CREATE TABLE IF NOT EXISTS Submissions (
      submission_id TEXT PRIMARY KEY,
      credit_proposal_id TEXT,
      customer_cif TEXT NOT NULL,
      customer_name TEXT NOT NULL,
      ao_name TEXT NOT NULL,
      ao_code TEXT NOT NULL,
      verification_status TEXT NOT NULL DEFAULT 'Pending',
      submission_status TEXT NOT NULL DEFAULT 'Received',

      FOREIGN KEY (credit_proposal_id)
        REFERENCES CreditProposal(credit_proposal_id)
    );
    

    CREATE TABLE IF NOT EXISTS proposal_id_sequences (
      registration_year INTEGER PRIMARY KEY,
      last_sequence INTEGER NOT NULL
        CHECK (last_sequence BETWEEN 1 AND 9999)
        );
    
    CREATE TABLE IF NOT EXISTS SubmissionIdSequences (
      registration_year INTEGER NOT NULL,
      registration_month INTEGER NOT NULL
        CHECK (registration_month BETWEEN 1 AND 12),
      last_sequence INTEGER NOT NULL
        CHECK (last_sequence BETWEEN 1 AND 9999),

      PRIMARY KEY (registration_year,registration_month)
    );

    CREATE TABLE IF NOT EXISTS SubmittedRequestTypes(
      submission_id TEXT NOT NULL,
      request_type TEXT NOT NULL,

      PRIMARY KEY (submission_id, request_type),

      FOREIGN KEY (submission_id)
        REFERENCES Submissions(submission_id)
    );
        
    CREATE TABLE IF NOT EXISTS ProposalRequestTypes (
      credit_proposal_id TEXT NOT NULL,
      request_type TEXT NOT NULL,

      PRIMARY KEY (credit_proposal_id, request_type),

      FOREIGN KEY (credit_proposal_id)
        REFERENCES CreditProposal(credit_proposal_id)  
      );
      "
  )?;

  Ok(conn)
}


pub fn log_submission(
  conn: &mut Connection,
  submission: Submission,
  year:i32,
  month:i32,
) -> Result<SubmittedProposal> {
  let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;

  let submission_id_sequence: i64 = next_submission_id_sequence(&tx, year, month)?;
  let submission_id:String = format!(
    "SUB{:02}{:02}{:04}",
    year % 100,
    month % 100,
    submission_id_sequence,
  );

  tx.execute(
    "INSERT INTO Submissions (submission_id,customer_cif,customer_name,ao_name,ao_code) 
    VALUES (?1,?2,?3,?4,?5)",
    params![
      &submission_id,
      submission.get_submission_customer_cif(),
      submission.get_submission_customer_name(),
      submission.get_submission_ao_name(),
      submission.get_submission_ao_code(),
    ],
  )?;

  for request_type in submission.get_submission_request_type() {
    tx.execute(
        " INSERT INTO SubmittedRequestTypes (
          submission_id,
          request_type
        ) VALUES (?1,?2)",
        params![
          &submission_id,
          request_type.as_str(),
        ],
    )?;
  }

  tx.commit()?;

  println!("Submission logged. Submission ID is {}",submission_id);

  Ok(SubmittedProposal::new(
    submission_id,
    submission,
  ))

}

pub fn log_credit_proposal(
  conn: &mut Connection,
  proposal: &mut SubmittedProposal,
  year:i32,
) -> Result<CreditProposal> {

  let is_verified = proposal.get_verification_status() == &VerificationStatus::Verified;

  if !is_verified {
    return Err(rusqlite::Error::InvalidQuery);
  }

  let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;

  //checking for verification status in database

  let (saved_status, existing_cb_id):(String,Option<String>) = tx.query_row(
    "SELECT verification_status,credit_proposal_id
    FROM Submissions
    WHERE submission_id =?",
    params![proposal.get_submission_id()],
    |row|Ok((row.get(0)?,row.get(1)?)),
  )?;

  if saved_status != VerificationStatus::Verified.as_str() || existing_cb_id.is_some() {
    return Err(rusqlite::Error::InvalidQuery);
  }

  if proposal.get_credit_proposal_id().is_some() {
    return Err(rusqlite::Error::InvalidQuery);
  }

  let proposal_id_sequence = next_proposal_id_sequence(&tx, year)?;

  let proposal_id = format!(
    "CB{:02}{:04}",
    year % 100,
    proposal_id_sequence,
  );

  tx.execute (
    "INSERT INTO CreditProposal (credit_proposal_id,customer_cif,customer_name,ao_name,ao_code) VALUES (?1,?2,?3,?4,?5)",
    params![
      &proposal_id,
      proposal.get_submitted_cif(),
      proposal.get_submitted_name(),
      proposal.get_submitted_ao_name(),
      proposal.get_submitted_ao_code(),
        ],
      )?;

  for request_type in proposal.get_submitted_request_type() {
    tx.execute(
      " INSERT INTO ProposalRequestTypes (
        credit_proposal_id,
        request_type
      ) VALUES (?1,?2)",
      params![
        &proposal_id,
        request_type.as_str(),
        ],
      )?;
    }

    //Update the submission_status of the SubmittedProposal in the Submissions table.

  let update_submission_status = tx.execute (
    "UPDATE Submissions
    SET credit_proposal_id = ?1,
        submission_status = ?2
    WHERE submission_id = ?3
      AND verification_status = ?4
      AND credit_proposal_id is NULL
    ",
    params![
      &proposal_id,
      SubmissionStatus::Accepted.as_str(),
      proposal.get_submission_id(),
      VerificationStatus::Verified.as_str(),
    ],
  )?;

  if update_submission_status != 1 {
    return Err(rusqlite::Error::InvalidQuery);
  }
  
  tx.commit()?;

  proposal.assign_credit_proposal_id(proposal_id.clone());

  proposal.set_submission_status(SubmissionStatus::Accepted);

  println!("Credit proposal logged. Proposal ID is {}",proposal_id);

  Ok(CreditProposal::new(
    proposal_id, proposal.get_submitted_cif().to_string(), proposal.get_submitted_name().to_string(),proposal.get_submitted_ao_name().to_string(),proposal.get_submitted_ao_code().to_string(),proposal.get_submitted_request_type().to_vec()
    
    ))

}

pub fn query_submission (
  conn: &Connection,
  submission_id: &str,
) -> Result<SubmittedProposal> {

  //Retrieving the main submitted proposal

  let (sub_id,cp_id,cif,name,ao_name,ao_code,ver_stat,sub_stat): 
  (String,Option<String>,String,String,String,String,String,String) = conn.query_row (
    "SELECT
        submission_id,
        credit_proposal_id,
        customer_cif,
        customer_name,
        ao_name,
        ao_code,
        verification_status,
        submission_status
        FROM Submissions
        WHERE submission_id =?1
    ",
    [submission_id],
    |row| {
      Ok((
        row.get(0)?,
        row.get(1)?,
        row.get(2)?,
        row.get(3)?,
        row.get(4)?,
        row.get(5)?,
        row.get(6)?,
        row.get(7)?,
      ))
    },
  )?;

  let mut stmt = conn.prepare(
    "SELECT request_type
    FROM SubmittedRequestTypes
    WHERE submission_id = ?1
    ORDER BY request_type"
  )?;

  //Convert database strings into RequestType variants

  let request_types: Vec<RequestType> = stmt
        .query_map([submission_id], |row| {
            let value: String = row.get(0)?;

            let request_type = match value.as_str() {
                "New" => RequestType::New,
                "Increase" => RequestType::Increase,
                "Reduction" => RequestType::Reduction,
                "Amendment" => RequestType::Amendment,
                "Cancellation" => RequestType::Cancellation,
                "Annual Review" => RequestType::AnnualReview,
                "Interim Review" => RequestType::InterimReview,
                "Discussion" => RequestType::Discussion,

                _ => return Err(
                    rusqlite::Error::FromSqlConversionFailure(
                        0,
                        rusqlite::types::Type::Text,
                        Box::new(std::io::Error::new(
                            std::io::ErrorKind::InvalidData,
                            format!("Unknown request type: {value}"),
                        )),
                    )
                ),
            };

            Ok(request_type)
        })?
        .collect::<Result<Vec<RequestType>>>()?;

  let submission = Submission::new(
      cif,
      name,
      ao_name,
      ao_code,
      request_types,
    );

    let verification_status: VerificationStatus = match ver_stat.as_str() {
      "Pending" => VerificationStatus::Pending,
      "Verified" => VerificationStatus::Verified,
      "RequiresAmendment" => VerificationStatus::RequiresAmendment,
      "Manual Review" => VerificationStatus::ManualReview,
      _ => return Err(rusqlite::Error::InvalidQuery),
    };

    let submission_status: SubmissionStatus = match sub_stat.as_str() {
      "Received" => SubmissionStatus::Received,
      "Accepted" => SubmissionStatus::Accepted,
      "Requires Amendment" => SubmissionStatus::RequiresAmendment,
      _ => return Err(rusqlite::Error::InvalidQuery),
    };



  Ok(SubmittedProposal::from_database(
    sub_id,
    submission,
    cp_id,
    verification_status,
    submission_status,
  ))

 
}

pub fn query_proposal(
    conn: &Connection,
    proposal_id: &str,
) -> Result<CreditProposal> {

    // 1. Retrieve the main credit proposal
    let (id, cif, name, ao_name, ao_code):
        (String, String, String, String, String) = conn.query_row(
        "SELECT
            credit_proposal_id,
            customer_cif,
            customer_name,
            ao_name,
            ao_code
         FROM CreditProposal
         WHERE credit_proposal_id = ?1",
        [proposal_id],
        |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
            ))
        },
    )?;

    // 2. Retrieve all request types for this proposal
    let mut stmt = conn.prepare(
        "SELECT request_type
         FROM ProposalRequestTypes
         WHERE credit_proposal_id = ?1
         ORDER BY request_type"
    )?;

    // 3. Convert database strings into RequestType variants
    let request_types: Vec<RequestType> = stmt
        .query_map([proposal_id], |row| {
            let value: String = row.get(0)?;

            let request_type = match value.as_str() {
                "New" => RequestType::New,
                "Increase" => RequestType::Increase,
                "Reduction" => RequestType::Reduction,
                "Amendment" => RequestType::Amendment,
                "Cancellation" => RequestType::Cancellation,
                "Annual Review" => RequestType::AnnualReview,
                "Interim Review" => RequestType::InterimReview,
                "Discussion" => RequestType::Discussion,

                _ => return Err(
                    rusqlite::Error::FromSqlConversionFailure(
                        0,
                        rusqlite::types::Type::Text,
                        Box::new(std::io::Error::new(
                            std::io::ErrorKind::InvalidData,
                            format!("Unknown request type: {value}"),
                        )),
                    )
                ),
            };

            Ok(request_type)
        })?
        .collect::<Result<Vec<RequestType>>>()?;

    // 4. Reconstruct the complete CreditProposal
    Ok(CreditProposal::new(
        id,
        cif,
        name,
        ao_name,
        ao_code,
        request_types,
    ))
}



//Function to becalled by service.rs 
pub fn update_verification_status (
  conn: &Connection,
  proposal: &mut SubmittedProposal,
  verification_status :VerificationStatus,
) -> Result<()> {
  //determine the status of the submission
  let submission_status = match verification_status {
    VerificationStatus::Verified => SubmissionStatus::Received,
    VerificationStatus::RequiresAmendment => SubmissionStatus::RequiresAmendment,
    VerificationStatus::ManualReview => SubmissionStatus::Received,
    VerificationStatus::Pending => {
      return Err(rusqlite::Error::InvalidQuery);
    }
  };

  //Update SQLite
  let updated = conn.execute(
    "UPDATE Submissions
    SET verification_status = ?1,
        submission_status = ?2
    WHERE submission_id = ?3
      AND verification_status = 'Pending'
      AND credit_proposal_id IS NULL
    ",
    params![
      verification_status.as_str(),
      submission_status.as_str(),
      proposal.get_submission_id(),
    ],
  )?;

  if updated != 1 {
    return Err(rusqlite::Error::InvalidQuery);
  }

  //updating Rust Object after SQLite succeeds
  proposal.set_verification_status(verification_status);
  proposal.set_submission_status(submission_status);


  Ok(())
  



}

//declaring non public functions for the proposal id & submisison id generator
fn next_proposal_id_sequence (
  tx: &rusqlite::Transaction<'_>,
  year: i32,
) -> rusqlite::Result<i64> {
  let sequence: i64 = tx.query_row(
    "INSERT INTO proposal_id_sequences (
    registration_year,
    last_sequence)
    VALUES(?1,1)
    ON CONFLICT(registration_year)
    DO UPDATE SET last_sequence = last_sequence +1
    RETURNING last_sequence",
    params![year],
    |row| row.get(0),
  )?;
  Ok(sequence)
}

fn next_submission_id_sequence(
  tx: &rusqlite::Transaction<'_>,
  year:i32,
  month:i32,
) -> rusqlite::Result<i64> {
  let sequence: i64 = tx.query_row(
    "INSERT INTO SubmissionIdSequences (
    registration_year,
    registration_month,
    last_sequence)
    VALUES(?1,?2,1)
    ON CONFLICT(registration_year,registration_month)
    DO UPDATE SET last_sequence = last_sequence+1
    RETURNING last_sequence",
    params![year,month],
    |row|row.get(0),

  )?;
  Ok(sequence)
}