use brco_pas::models::{SubmittedProposal,RequestType,Submission,VerificationStatus};
use brco_pas::validation::{validate};
use brco_pas::parser::{parse_pdf};
use brco_pas::database::{initialise_database, log_credit_proposal, log_submission, query_proposal, query_submission, update_verification_status};

//declaring program constants
const DB_FILEPATH: &str = "db/test_db_three.db";

fn main() -> Result<(), Box<dyn std::error::Error>> {

  println!("PARSING PDF....");

  let filepath = parse_pdf("sample_data/sample_proposal_four_v2.pdf")?;

  println!("PDF SUCCESSFULLY PARSED - DETAILS EXTRACTED ARE \n {:#?}",filepath);

  println!("GETTING SUBMITTED DETAILS...");

  let submission: Submission = Submission::new(
    String::from("102935"),
    String::from("Test 5 Sendirian Berhad"),
    String::from("Test AO Four"),
    String::from("106"),
    vec![RequestType::Discussion, RequestType::InterimReview],
  );


  println!("SUBMITTED DETAILS RECEIVED\n {:#?}\n", submission);

 



  let mut conn = initialise_database(DB_FILEPATH)?;

  let mut db_submission = log_submission(&mut conn, submission, 2026, 12)?;

  println!("Submission logged in {:#?}",db_submission);

  let validator = validate(&db_submission, &filepath);

  println!("The verification status is {:#?}",validator);

  update_verification_status(&conn, &mut db_submission, validator.verification_status)?;

  let cp_registration = log_credit_proposal(&mut conn,&mut db_submission,2026)?;

  let queried_submission = query_submission(&conn, "SUB26120009")?;

  println!("queried_submission is {:#?}\n",queried_submission);

  println!("Credit proposal = {:#?}",cp_registration);



  Ok(())

}