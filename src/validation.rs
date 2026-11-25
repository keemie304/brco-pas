/*
This module takes the data inputted by the AOs in the Microsoft Forms and the customer data extracted
from the Credit Proposal and evaluates whether they are a match.

A match will return 'true' while a mismatch will return 'false'.

 */
use crate::models::{SubmittedProposal,PDFExtract,RequestType,VerificationStatus};

pub fn validate(submission: &SubmittedProposal, extracted: &PDFExtract) -> VerificationStatus {

  let cif_check: bool = validate_cif(&submission, &extracted);

  let name_check: bool = validate_name(&submission, &extracted);

  let ao_name_check: bool = validate_ao_name(&submission, &extracted);

  let ao_code_check: bool = validate_ao_code(&submission, &extracted);

  let request_type_check: bool = validate_ao_request_type(&submission, &extracted);

  let validator: bool = cif_check && name_check && ao_name_check && ao_code_check && request_type_check;

  match validator {
    false => {
      println!("Data mismatch found between submitted details and uploaded credit proposal");
      VerificationStatus::RequiresAmendment
    }
    true => {
      println!("Data on submitted details and uploaded credit proposal matches.");
      VerificationStatus::Verified
    }
  }


}

pub fn validate_cif(submission: &SubmittedProposal,extracted:&PDFExtract) -> bool {
  let submission_cif: &str = submission.get_submitted_cif();

  let extract_cif: &str = extracted.get_extracted_cif();

  let matched: bool = submission_cif == extract_cif;

  match matched {
    false => {
      println!("CIF on Submission and Uploaded credit proposal does not match");
      matched
    }
    true => {
      println!("CIF on Submission and Uploaded Credit proposal matches.");
      matched
    }
  }

}

pub fn validate_name(submission: &SubmittedProposal,extracted:&PDFExtract) -> bool {
  let submission_name: &str = submission.get_submitted_name();

  let extract_name: &str = extracted.get_extracted_name();

  let matched: bool = submission_name == extract_name;

  match matched {
    false => {
      println!("Customer Name on Submission and Uploaded credit proposal does not match");
      matched
    }
    true => {
      println!("Customer Name on Submission and Uploaded Credit proposal matches.");
      matched
    }

  }
}

pub fn validate_ao_name(submission:&SubmittedProposal,extracted:&PDFExtract) -> bool {
  let submitted_ao_name: &str = submission.get_submitted_ao_name();

  let extracted_ao_name: &str = extracted.get_extracted_ao_name();

  let matched: bool = submitted_ao_name == extracted_ao_name;

  match matched {
    false => {
      println!("AO Name on Submission and Uploaded Credit Proposal does not match")
    }
    true => {
      println!("AO Name on Submission and Uploaded Credit proposal matches")
    }
  }
  matched
}

pub fn validate_ao_code(submission:&SubmittedProposal,extracted:&PDFExtract) -> bool {
  let submitted_ao_code: &str = submission.get_submitted_ao_code();

  let extracted_ao_code: &str = extracted.get_extracted_ao_code();

  let matched: bool = submitted_ao_code == extracted_ao_code;

  match matched {
    false => {
      println!("AO Code on Submission and Uploaded Credit Proposal does not match")
    }
    true => {
      println!("AO Code on Submission and Uploaded Credit proposal matches")
    }
  }
  matched
}

pub fn validate_ao_request_type(submission:&SubmittedProposal,extracted:&PDFExtract) -> bool {
  let submitted_ao_request_type= submission.get_submitted_request_type().to_vec();

  let extracted_request_type  = extracted.get_extracted_request_type().to_vec();

  let matched: bool = submitted_ao_request_type == extracted_request_type;

  match matched {
    false => {
      println!("Request Type on Submission and Uploaded Credit Proposal does not match")
    }
    true => {
      println!("Request Type on Submission and Uploaded Credit proposal matches")
    }
  }
  matched
}
