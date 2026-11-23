use brco_pas::validation::{validate,validate_cif,validate_name,validate_ao_name,validate_ao_code,validate_ao_request_type};
use brco_pas::models::{CreditProposal, PDFExtract, RequestType, SubmittedProposal};


#[test]
fn test_matching_customer_name() {
  let test_submission = SubmittedProposal::new(
    String::from("123456"),
    String::from("Test Customer"),
    String::from("Test AO"),
    String::from("100"),
    vec![
      RequestType::Increase,
      RequestType::AnnualReview,
    ],
  );

  let test_extracted = PDFExtract::new(
    String::from("123456"),
    String::from("Test Customer"),
    String::from("Test AO"),
    String::from("100"),
    vec![
      RequestType::Increase,
      RequestType::AnnualReview,
    ],
  );

  let result: bool = validate_name(&test_submission, &test_extracted);

  assert!(result);



}