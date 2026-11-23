use brco_pas::validation::{validate,validate_cif,validate_name,validate_ao_name,validate_ao_code,validate_ao_request_type};
use brco_pas::models::{CreditProposal, PDFExtract, RequestType, SubmittedProposal};

//Tests for validate function in validation.rs
#[test]
fn test_validate_conducts_all_validation_checks() {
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

  let result: bool = validate(&test_submission, &test_extracted);

  assert!(result);
}

#[test]
fn test_if_validate_catches_cif_mismatch() {
   let test_submission = SubmittedProposal::new(
    String::from("234567"),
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
    String::from("Test Customer Two"),
    String::from("Test AO"),
    String::from("100"),
    vec![
      RequestType::Increase,
      RequestType::AnnualReview,
    ],
  );

  let result: bool = validate(&test_submission, &test_extracted);
  
  assert!(!result)
}

#[test]
fn test_if_validate_catches_customer_name_mismatch() {
   let test_submission = SubmittedProposal::new(
    String::from("123456"),
    String::from("Test Customer A"),
    String::from("Test AO"),
    String::from("100"),
    vec![
      RequestType::Increase,
      RequestType::AnnualReview,
    ],
  );

  let test_extracted = PDFExtract::new(
    String::from("123456"),
    String::from("Test Customer Two"),
    String::from("Test AO"),
    String::from("100"),
    vec![
      RequestType::Increase,
      RequestType::AnnualReview,
    ],
  );

  let result: bool = validate(&test_submission, &test_extracted);
  
  assert!(!result)
}

#[test]
fn test_if_validate_catches_ao_name_mismatch() {
  let test_submission = SubmittedProposal::new(
    String::from("123456"),
    String::from("Test Customer"),
    String::from("Test AO One"),
    String::from("100"),
    vec![
      RequestType::Increase,
      RequestType::AnnualReview,
    ],
  );

  let test_extracted = PDFExtract::new(
    String::from("123456"),
    String::from("Test Customer"),
    String::from("Test AO Two"),
    String::from("100"),
    vec![
      RequestType::Increase,
      RequestType::AnnualReview,
    ],
  );

  let result: bool = validate(&test_submission, &test_extracted);
  
  assert!(!result)
}

#[test]
fn test_if_validate_catches_ao_code_mismatch() {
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
    String::from("101"),
    vec![
      RequestType::Increase,
      RequestType::AnnualReview,
    ],
  );

  let result: bool = validate(&test_submission, &test_extracted);
  
  assert!(!result)
}

#[test]
fn test_if_validate_catches_request_type_mismatch() {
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
      RequestType::InterimReview,
    ],
  );

  let result: bool = validate(&test_submission, &test_extracted);
  
  assert!(!result)
}

// Tests for Customer CIF validation
#[test]
fn test_matching_customer_cif() {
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

  let result: bool = validate_cif(&test_submission, &test_extracted);

  assert!(result);
}

#[test]
fn test_validation_rejects_customer_cif_mismatch() {
  let test_submission = SubmittedProposal::new(
    String::from("234567"),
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
    String::from("Test Customer Two"),
    String::from("Test AO"),
    String::from("100"),
    vec![
      RequestType::Increase,
      RequestType::AnnualReview,
    ],
  );

  let result: bool = validate_cif(&test_submission, &test_extracted);

  assert!(!result);
}

// Tests for Customer Name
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

#[test]
fn test_validation_rejects_customer_name_mismatch() {
  let test_submission = SubmittedProposal::new(
    String::from("123456"),
    String::from("Test Customer One"),
    String::from("Test AO"),
    String::from("100"),
    vec![
      RequestType::Increase,
      RequestType::AnnualReview,
    ],
  );

  let test_extracted = PDFExtract::new(
    String::from("123456"),
    String::from("Test Customer Two"),
    String::from("Test AO"),
    String::from("100"),
    vec![
      RequestType::Increase,
      RequestType::AnnualReview,
    ],
  );

  let result: bool = validate_name(&test_submission, &test_extracted);

  assert!(!result);
}

// Tests for Submitting AO name

#[test]
fn test_if_validate_ao_name_successfully_validates_matching_ao_name() {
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

  let result: bool = validate_ao_name(&test_submission, &test_extracted);

  assert!(result);
}

#[test]
fn test_if_validate_ao_name_catches_mismatch() {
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
    String::from("Test AO Two"),
    String::from("100"),
    vec![
      RequestType::Increase,
      RequestType::AnnualReview,
    ],
  );

  let result: bool = validate_ao_name(&test_submission, &test_extracted);

  assert!(!result);
}

// Tests for validate_ao_code function
#[test]
fn test_if_validate_ao_code_successfully_validates_matching_ao_code() {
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

  let result: bool = validate_ao_code(&test_submission, &test_extracted);

  assert!(result);
}

#[test]
fn test_if_validate_ao_code_catches_mismatch() {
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
    String::from("Test AO Two"),
    String::from("102"),
    vec![
      RequestType::Increase,
      RequestType::AnnualReview,
    ],
  );

  let result: bool = validate_ao_code(&test_submission, &test_extracted);

  assert!(!result);
}

// Tests for validate_request_type function

#[test]
fn test_if_validate_request_type_successfully_validates_matching_request_type() {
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

  let result: bool = validate_ao_request_type(&test_submission, &test_extracted);

  assert!(result);
}

#[test]
fn test_if_validate_request_type_catches_mismatch() {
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
    String::from("Test AO Two"),
    String::from("100"),
    vec![
      RequestType::Increase,
      RequestType::InterimReview,
    ],
  );

  let result: bool = validate_ao_request_type(&test_submission, &test_extracted);

  assert!(!result);
}

// General tests

#[test]
fn test_if_validation_rs_catches_empty_submission() {
  let test_submission = SubmittedProposal::new(
    String::from(""),
    String::from(""),
    String::from(""),
    String::from(""),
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

  let result: bool = validate(&test_submission, &test_extracted);

  assert!(!result);
}