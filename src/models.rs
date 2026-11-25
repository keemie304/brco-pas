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
  pub fn get_submission_customer_cif(&self) -> &str {
    &self.customer_cif
  }
  pub fn get_submission_customer_name(&self) -> &str {
    &self.customer_name
  }
  pub fn get_submission_ao_name(&self) -> &str {
    &self.ao_name
  }
  pub fn get_submission_ao_code(&self) -> &str {
    &self.ao_code
  }
  pub fn get_submission_request_type(&self) -> &[RequestType] {
    &self.request_type
  }
}


#[derive(Debug)]
pub struct SubmittedProposal {
  submission_id:String,
  submission: Submission,
  credit_proposal_id: Option<String>,
  verification_status: VerificationStatus,
  submission_status: SubmissionStatus,
}
impl SubmittedProposal {
  pub fn new (
    submission_id:String,
    submission: Submission,
  ) -> Self {
    Self{submission_id, submission,credit_proposal_id:None,verification_status:VerificationStatus::Pending,submission_status: SubmissionStatus::Received}
  }
  pub fn from_database(
    submission_id:String,
    submission: Submission,
    credit_proposal_id: Option<String>,
    verification_status: VerificationStatus,
    submission_status: SubmissionStatus
  ) -> Self {
    Self{submission_id,submission,credit_proposal_id,verification_status,submission_status}
  }
  pub fn get_submission_id(&self) -> &str {
    &self.submission_id
  }
  pub fn get_credit_proposal_id(&self) -> Option<&str> {
    self.credit_proposal_id.as_deref()
  }
  pub fn get_submitted_cif(&self) -> &str {
    &self.submission.customer_cif
  }
  pub fn get_submitted_name(&self) -> &str {
    &self.submission.customer_name
  }
  pub fn get_submitted_ao_name(&self) -> &str {
    &self.submission.ao_name
  }
  pub fn get_submitted_ao_code(&self) -> &str {
    &self.submission.ao_code
  }
  pub fn get_submitted_request_type(&self) -> &[RequestType] {
    &self.submission.request_type
  }
  pub fn get_verification_status(&self) -> &VerificationStatus {
    &self.verification_status
  }
  pub fn get_submission_status(&self) -> &SubmissionStatus {
    &self.submission_status
  }
  // private methods to update verification status & submission_status
  pub(crate) fn set_verification_status(
    &mut self,
    status: VerificationStatus,
  ) {
    self.verification_status = status;
  }
  pub(crate) fn set_submission_status(
    &mut self,
    status: SubmissionStatus
  ) {
    self.submission_status = status;
  }
  pub(crate) fn assign_credit_proposal_id (
    &mut self,
    id: String,
  ) {
    self.credit_proposal_id = Some(id);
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
  pub fn get_proposal_request_type(&self) -> &[RequestType] {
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
  RequiresAmendment,
  ManualReview,
}
impl VerificationStatus {
  pub fn as_str(&self) -> &'static str {
    match self  {
      VerificationStatus::Pending => "Pending",
      VerificationStatus::Verified => "Verified",
      VerificationStatus::RequiresAmendment => "RequiresAmendment",
      VerificationStatus::ManualReview => "Manual Review",
    }
  }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq,Default)]
pub enum SubmissionStatus {
  #[default]
  Received,
  Accepted,
  RequiresAmendment,
}
impl SubmissionStatus {
  pub fn as_str(&self) -> &'static str {
    match self {
      SubmissionStatus::Received => "Received",
      SubmissionStatus::Accepted => "Accepted",
      SubmissionStatus::RequiresAmendment => "Requires Amendment",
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

/*

struct currently unused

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
 */