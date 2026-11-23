use brco_pas::models::RequestType::InterimReview;
use brco_pas::models::{SubmittedProposal,RequestType};
use brco_pas::validation::{validate};
use brco_pas::parser::{parse_pdf};
use brco_pas::database::{initialise_database,create_entry,query_proposal};



const DB_FILEPATH: &str = "db/test_db_one.db";

fn main() -> Result<(), Box<dyn std::error::Error>> {

  let filepath = parse_pdf("sample_data/sample_proposal_five_v2.pdf")?;

  let submission = SubmittedProposal::new(
    String::from("900484"),
    String::from("Test Customer 5 Pte Ltd"),
    String::from("Test AO Five"),
    String::from("121"),
    vec![RequestType::Increase, RequestType::InterimReview],
  );

  println!("{:?}\n",filepath);

  println!("{:?}\n", submission);

  let validation_check = validate(&submission, &filepath);

  let mut conn = initialise_database("db/test_db_two.db")?;

  if validation_check  {
    let entry = create_entry(&mut conn, &submission, 2027)?;
    println!("{:?}",entry);
  } else {
    println!("Data mismatch");
  }

  

  let query = query_proposal(&conn, "CB270001")?;

  println!("{:?}",query);

  Ok(())

}