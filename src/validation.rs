

/*
This module takes the data inputted by the AOs in the Microsoft Forms and the customer data extracted
from the Credit Proposal and evaluates whether they are a match.

A match will return 'true' while a mismatch will return 'false'.

 */
use crate::models::{PDFExtract, RequestType, SubmittedProposal, VerificationError::{self, MissingRequestType}, VerificationReport, VerificationStatus};
use std::{collections::HashSet, hash::Hash};

pub fn validate(submission: &SubmittedProposal, extraction: &PDFExtract) -> VerificationReport {
  let checks = [
    validate_cif(submission,extraction),
    validate_name(submission,extraction),
    validate_ao_name(submission,extraction),
    validate_ao_code(submission,extraction),
  ];

  let mut errors: Vec<VerificationError> = checks.into_iter().filter_map(|result|result.err()).collect();

  errors.extend(
    validate_request_type(submission, extraction)
  );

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

pub fn validate_request_type(
  submission: &SubmittedProposal,
  extracted: &PDFExtract,
) -> Vec<VerificationError> {
  let submitted_types: &[RequestType] = submission.get_submitted_request_type();
  let extracted_types: &[RequestType] = extracted.get_extracted_request_type();

  let submitted_set: HashSet<RequestType> = submitted_types.iter().copied().collect();

  let extracted_set: HashSet<RequestType> = extracted_types.iter().copied().collect();

  let mut error_vec: Vec<VerificationError> =  Vec::new();

  if submitted_set.is_empty() && extracted_set.is_empty() {
     error_vec.push(VerificationError::RequestTypeMissing);
  }

  if submitted_set.len() != submitted_types.len() || extracted_set.len() != extracted_types.len() {
    error_vec.push(VerificationError::RequestTypeMismatch);
  }

  for missing in submitted_set.difference(&extracted_set) {
    error_vec.push(
      VerificationError::MissingRequestType(*missing)
    );
  }

  for unexpected in extracted_set.difference(&submitted_set) {
    error_vec.push(
      VerificationError::UnexpectedRequestType(*unexpected)
    );
  }



  error_vec
}