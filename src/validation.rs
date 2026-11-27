

/*
This module takes the data inputted by the AOs in the Microsoft Forms and the customer data extracted
from the Credit Proposal and evaluates whether they are a match.

A match will return 'true' while a mismatch will return 'false'.

 */
use crate::models::{SubmittedProposal,PDFExtract,RequestType,VerificationStatus,VerificationError,VerificationReport};

pub fn validate(submission: &SubmittedProposal, extraction: &PDFExtract) -> VerificationReport {
  let checks = [
    validate_cif(submission,extraction),
    validate_name(submission,extraction),
    validate_ao_name(submission,extraction),
    validate_ao_code(submission,extraction),
    validate_request_type(submission, extraction),
  ];

  let errors: Vec<VerificationError> = checks.into_iter().filter_map(|result|result.err()).collect();

  let verification_status = if errors.is_empty() {
    VerificationStatus::Verified
  } else {
    VerificationStatus::RequiresAmendment
  };

  VerificationReport {
    verification_status,
    errors,
  }
}

pub fn validate_cif(submission: &SubmittedProposal, extracted: &PDFExtract) -> Result<(),VerificationError> {
  let submission_cif: &str = submission.get_submitted_cif();

  let extract_cif: &str = extracted.get_extracted_cif();

  if submission_cif != extract_cif {
    return Err(VerificationError::CIFMismatch);
  }

  Ok(())
}

pub fn validate_name(submission: &SubmittedProposal, extracted: &PDFExtract) -> Result<(),VerificationError> {
  let submission_name: &str = submission.get_submitted_name();

  let extract_name: &str = extracted.get_extracted_name();

  if submission_name != extract_name {
    return Err(VerificationError::CustomerNameMismatch);
  }

  Ok(())
}

pub fn validate_ao_name(submission:&SubmittedProposal,extracted:&PDFExtract) -> Result<(),VerificationError> {
  let submitted_ao_name: &str = submission.get_submitted_ao_name();
  let extracted_ao_name: &str = extracted.get_extracted_ao_name();

  if submitted_ao_name != extracted_ao_name {
    return Err(VerificationError::AONameMismatch);
  }
  Ok(())
}

pub fn validate_ao_code(submission: &SubmittedProposal,extracted:&PDFExtract) -> Result<(),VerificationError> {
  let submitted_ao_code: &str = submission.get_submitted_ao_code();

  let extracted_ao_code: &str = extracted.get_extracted_ao_code();

  if submitted_ao_code != extracted_ao_code {
    return Err(VerificationError::AOCodeMismatch);
  }

  Ok(())

}

pub fn validate_request_type(submission:&SubmittedProposal, extracted: &PDFExtract) -> Result<(),VerificationError> {
  let submitted_request_type= submission.get_submitted_request_type().to_vec();

  let extracted_request_type  = extracted.get_extracted_request_type().to_vec();

  if submitted_request_type != extracted_request_type {
    return Err(VerificationError::RequestTypeMismatch);
  }

  Ok(())
}