use brco_pas::models::{SubmittedProposal,RequestType};
use brco_pas::validation::{validate};
use brco_pas::parser::{parse_pdf};
use brco_pas::database::{initialise_database,create_entry,query_proposal};

//declaring program constants
const DB_FILEPATH: &str = "db/test_db_two.db";

fn main() -> Result<(), Box<dyn std::error::Error>> {

  println!("PARSING PDF....");

  let filepath = parse_pdf("sample_data/sample_proposal_four_v2.pdf")?;

  println!("PDF SUCCESSFULLY PARSED - DETAILS EXTRACTED ARE \n {:#?}",filepath);

  println!("GETTING SUBMITTED DETAILS...");

  let submission = SubmittedProposal::new(
    String::from("102965"),
    String::from("Test Four Sendirian Berhad"),
    String::from("Test AO Four"),
    String::from("106"),
    vec![RequestType::Discussion, RequestType::AnnualReview],
  );


  println!("SUBMITTED DETAILS RECEIVED\n {:#?}\n", submission);

  let validation_check = validate(&submission, &filepath);

  let mut conn = initialise_database(DB_FILEPATH)?;
  /*
  if validation_check  {
    create_entry(&mut conn, &submission, 2026)?;
  } else {
    println!("Data mismatch, submitted proposal cannot be logged onto database until manual review");
  }

   */

  let query = query_proposal(&conn, "CB260009")?;

  println!("{:#?}",query);

  Ok(())

}