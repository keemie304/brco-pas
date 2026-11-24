/*
This file contains the datastructs and its associated functions that will be used throughout the program.
Throughout the program, the Primary identifier will be Credit_Proposal_ID which is in the format: CBYYXXXX
*/
#[derive(Debug)]
pub struct Submission {
  customer_cif: String,
  customer_name: String,
  ao_name: String,
  ao_code:String,
  request_type: Vec<RequestType>,
}
impl Submission {
  pub fn new (
    customer_cif: String,
    customer_name: String,
    ao_name:String,
    ao_code:String,
    request_type: Vec<RequestType>,
  ) -> Self {
    Self{customer_cif,customer_name,ao_name,ao_code,request_type}
  }
  pub fn get_submitted_customer_cif(&self) -> &str {
    &self.customer_cif
  }
  pub fn get_submitted_customer_name(&self) -> &str {
    &self.customer_name
  }
  pub fn get_submitted_ao_name(&self) -> &str {
    &self.ao_name
  }
  pub fn get_submitted_ao_code(&self) -> &str {
    &self.ao_code
  }
  pub fn get_submitted_request_type(&self) -> &Vec<RequestType> {
    &self.request_type
  }
}


#[derive(Debug)]
pub struct SubmittedProposal {
  submission_id:String,
  submission: Submission,
  verification_status: VerificationStatus,
}
impl SubmittedProposal {
  pub fn new (
    submission_id:String,
    submission: Submission,
    verification_status: VerificationStatus,
  ) -> Self {
    Self{submission_id, submission, verification_status}
  }
  pub fn get_submission_cif(&self) -> &str {
    &self.submission.customer_cif
  }
  pub fn get_submission_name(&self) -> &str {
    &self.submission.customer_name
  }
  pub fn get_submitted_ao_name(&self) -> &str {
    &self.submission.ao_name
  }
  pub fn get_submitted_ao_code(&self) -> &str {
    &self.submission.ao_code
  }
  pub fn get_submitted_request_type(&self) -> &Vec<RequestType> {
    &self.submission.request_type
  }
}

#[derive(Debug)]
pub struct CreditProposal {
  credit_proposal_id: String,
  customer_cif: String,
  customer_name: String,
  ao_name: String,
  ao_code:String,
  request_type:Vec<RequestType>,
}
impl CreditProposal {
  pub fn new (
    credit_proposal_id:String,
    customer_cif: String,
    customer_name: String,
    ao_name: String,
    ao_code:String,
    request_type:Vec<RequestType>,
  ) -> Self {
   Self{customer_cif,customer_name,credit_proposal_id,ao_name,ao_code,request_type}
  }
  pub fn get_cif(&self) -> &str {
    &self.customer_cif
  }
  pub fn get_name(&self) -> &str {
    &self.customer_name
  }
  pub fn get_proposal_id(&self) -> &str {
    &self.credit_proposal_id
  }
  pub fn get_proposal_ao_name(&self) -> &str {
    &self.ao_name
  }
  pub fn get_proposal_ao_code(&self) -> &str {
    &self.ao_code
  }
  pub fn get_proposal_request_type(&self) -> &Vec<RequestType> {
    &self.request_type
  }
}

#[derive(Debug)]
pub struct PDFExtract {
  extract_customer_cif: String,
  extract_customer_name: String,
  extract_ao_name: String,
  extract_ao_code: String,
  extract_request_type: Vec<RequestType>,
}
impl PDFExtract {
  pub fn new (
    extract_customer_cif: String,
    extract_customer_name: String,
    extract_ao_name: String,
    extract_ao_code: String,
    extract_request_type: Vec<RequestType>,
  ) -> Self {
    Self{extract_customer_cif,extract_customer_name,extract_ao_name,extract_ao_code,extract_request_type}
  }
  pub fn get_extracted_cif(&self) -> &str {
    &self.extract_customer_cif
  }
  pub fn get_extracted_name(&self) -> &str {
    &self.extract_customer_name
  }
  pub fn get_extracted_ao_name(&self) -> &str {
    &self.extract_ao_name
  }
  pub fn get_extracted_ao_code(&self) -> &str {
    &self.extract_ao_code
  }
  pub fn get_extracted_request_type(&self) -> &[RequestType] {
    &self.extract_request_type
  }
}

pub struct SubmissionId {
  submission_id: String,
  credit_proposal_id: String,
  ao_name: String,
  ao_code:String,
  submission_date:String,
}
impl SubmissionId {
  pub fn new (
    submission_id:String,
    credit_proposal_id: String,
    ao_name: String,
    ao_code:String,
    submission_date:String,
  ) -> Self {
    Self{submission_id,credit_proposal_id,ao_name,ao_code,submission_date}
  }
}

//declaring enums for immutable fields
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Approver {
  GCC,
  CCC,
  EXCO,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VerificationStatus {
  #[default]
  Pending,
  Verified,
  Mismatch,
  ManualReview,
}
impl VerificationStatus {
  pub fn as_str(&self) -> &'static str {
    match self  {
      VerificationStatus::Pending => "Pending",
      VerificationStatus::Verified => "Verified",
      VerificationStatus::Mismatch => "Mismatch",
      VerificationStatus::ManualReview => "Manual Review",
    }
  }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq,Default)]
enum SubmissionStatus {
  #[default]
  Pending,
  Accepted,
  RequiresAmendment,
}
impl SubmissionStatus {
  pub fn as_str(&self) -> &'static str {
    match self {
      SubmissionStatus::Pending => "Pending",
      SubmissionStatus::Accepted => "Accepted",
      SubmissionStatus::RequiresAmendment => "Required Amendment",
    }
  }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestType {
  New,
  Increase,
  Reduction,
  Amendment,
  Cancellation,
  AnnualReview,
  InterimReview,
  Discussion,
}
impl RequestType {
  pub fn as_str(&self) -> &'static str {
    match self {
            RequestType::New => "New",
            RequestType::Increase => "Increase",
            RequestType::Reduction => "Reduction",
            RequestType::Amendment => "Amendment",
            RequestType::Cancellation => "Cancellation",
            RequestType::AnnualReview => "Annual Review",
            RequestType::InterimReview => "Interim Review",
            RequestType::Discussion => "Discussion",
    }
  }
}

