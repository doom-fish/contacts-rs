//! Error and authorization types for Contacts operations.

use core::fmt;
use std::ffi::CStr;

use serde::{Deserialize, Serialize};

use crate::ffi;

/// Authorization state reported by `CNContactStore.authorizationStatus(for:)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum CNAuthorizationStatus {
    /// The not determined status.
    NotDetermined,
    /// The restricted status.
    Restricted,
    /// The denied status.
    Denied,
    /// The authorized status.
    Authorized,
    /// The limited status.
    Limited,
    /// An unrecognized authorization status.
    Unknown(i32),
}

impl CNAuthorizationStatus {
    pub(crate) const fn from_raw(raw: i32) -> Self {
        match raw {
            0 => Self::NotDetermined,
            1 => Self::Restricted,
            2 => Self::Denied,
            3 => Self::Authorized,
            4 => Self::Limited,
            other => Self::Unknown(other),
        }
    }

    /// Returns whether access is authorized.
    pub const fn is_authorized(self) -> bool {
        matches!(self, Self::Authorized | Self::Limited)
    }

    pub(crate) fn ensure_authorized(self) -> Result<(), ContactsError> {
        if self.is_authorized() {
            Ok(())
        } else {
            Err(ContactsError::NotAuthorized(self))
        }
    }
}

/// Typed wrapper for `CNErrorCode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum CNErrorCode {
    /// The communication error error code.
    CommunicationError,
    /// The data access error error code.
    DataAccessError,
    /// The authorization denied error code.
    AuthorizationDenied,
    /// The no accessable writable containers error code.
    NoAccessableWritableContainers,
    /// The unauthorized keys error code.
    UnauthorizedKeys,
    /// The feature disabled by user error code.
    FeatureDisabledByUser,
    /// The feature not available error code.
    FeatureNotAvailable,
    /// The record does not exist error code.
    RecordDoesNotExist,
    /// The inserted record already exists error code.
    InsertedRecordAlreadyExists,
    /// The containment cycle error code.
    ContainmentCycle,
    /// The containment scope error code.
    ContainmentScope,
    /// The parent record does not exist error code.
    ParentRecordDoesNotExist,
    /// The record identifier invalid error code.
    RecordIdentifierInvalid,
    /// The record not writable error code.
    RecordNotWritable,
    /// The parent container not writable error code.
    ParentContainerNotWritable,
    /// The validation multiple errors error code.
    ValidationMultipleErrors,
    /// The validation type mismatch error code.
    ValidationTypeMismatch,
    /// The validation configuration error error code.
    ValidationConfigurationError,
    /// The predicate invalid error code.
    PredicateInvalid,
    /// The policy violation error code.
    PolicyViolation,
    /// The client identifier invalid error code.
    ClientIdentifierInvalid,
    /// The client identifier does not exist error code.
    ClientIdentifierDoesNotExist,
    /// The client identifier collision error code.
    ClientIdentifierCollision,
    /// The change history expired error code.
    ChangeHistoryExpired,
    /// The change history invalid anchor error code.
    ChangeHistoryInvalidAnchor,
    /// The change history invalid fetch request error code.
    ChangeHistoryInvalidFetchRequest,
    /// The v Card malformed error code.
    VCardMalformed,
    /// The v Card summarization error error code.
    VCardSummarizationError,
    /// An unrecognized error code.
    Unknown(i64),
}

impl CNErrorCode {
    /// Creates a value from raw.
    pub const fn from_raw(raw: i64) -> Self {
        match raw {
            1 => Self::CommunicationError,
            2 => Self::DataAccessError,
            100 => Self::AuthorizationDenied,
            101 => Self::NoAccessableWritableContainers,
            102 => Self::UnauthorizedKeys,
            103 => Self::FeatureDisabledByUser,
            104 => Self::FeatureNotAvailable,
            200 => Self::RecordDoesNotExist,
            201 => Self::InsertedRecordAlreadyExists,
            202 => Self::ContainmentCycle,
            203 => Self::ContainmentScope,
            204 => Self::ParentRecordDoesNotExist,
            205 => Self::RecordIdentifierInvalid,
            206 => Self::RecordNotWritable,
            207 => Self::ParentContainerNotWritable,
            300 => Self::ValidationMultipleErrors,
            301 => Self::ValidationTypeMismatch,
            302 => Self::ValidationConfigurationError,
            400 => Self::PredicateInvalid,
            500 => Self::PolicyViolation,
            600 => Self::ClientIdentifierInvalid,
            601 => Self::ClientIdentifierDoesNotExist,
            602 => Self::ClientIdentifierCollision,
            603 => Self::ChangeHistoryExpired,
            604 => Self::ChangeHistoryInvalidAnchor,
            605 => Self::ChangeHistoryInvalidFetchRequest,
            700 => Self::VCardMalformed,
            701 => Self::VCardSummarizationError,
            other => Self::Unknown(other),
        }
    }

    /// Returns the raw framework value.
    pub const fn raw_value(self) -> i64 {
        match self {
            Self::CommunicationError => 1,
            Self::DataAccessError => 2,
            Self::AuthorizationDenied => 100,
            Self::NoAccessableWritableContainers => 101,
            Self::UnauthorizedKeys => 102,
            Self::FeatureDisabledByUser => 103,
            Self::FeatureNotAvailable => 104,
            Self::RecordDoesNotExist => 200,
            Self::InsertedRecordAlreadyExists => 201,
            Self::ContainmentCycle => 202,
            Self::ContainmentScope => 203,
            Self::ParentRecordDoesNotExist => 204,
            Self::RecordIdentifierInvalid => 205,
            Self::RecordNotWritable => 206,
            Self::ParentContainerNotWritable => 207,
            Self::ValidationMultipleErrors => 300,
            Self::ValidationTypeMismatch => 301,
            Self::ValidationConfigurationError => 302,
            Self::PredicateInvalid => 400,
            Self::PolicyViolation => 500,
            Self::ClientIdentifierInvalid => 600,
            Self::ClientIdentifierDoesNotExist => 601,
            Self::ClientIdentifierCollision => 602,
            Self::ChangeHistoryExpired => 603,
            Self::ChangeHistoryInvalidAnchor => 604,
            Self::ChangeHistoryInvalidFetchRequest => 605,
            Self::VCardMalformed => 700,
            Self::VCardSummarizationError => 701,
            Self::Unknown(raw) => raw,
        }
    }
}

/// Structured `NSError` details encoded by the Swift bridge.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NSErrorInfo {
    /// The domain.
    pub domain: String,
    /// The code.
    pub code: i64,
    /// The message.
    pub message: String,
}

impl fmt::Display for NSErrorInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({}) [{}]", self.message, self.code, self.domain)
    }
}

/// Errors returned by the Contacts bridge.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ContactsError {
    /// An invalid-argument error.
    InvalidArgument(String),
    /// A framework error.
    Framework(NSErrorInfo),
    /// An operation-failed error.
    OperationFailed(String),
    TimedOut(String),
    NotAuthorized(CNAuthorizationStatus),
}

impl fmt::Display for ContactsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidArgument(message) => write!(f, "invalid argument: {message}"),
            Self::Framework(error) => write!(f, "Contacts.framework error: {error}"),
            Self::OperationFailed(message) => write!(f, "contacts operation failed: {message}"),
            Self::TimedOut(message) => write!(f, "contacts operation timed out: {message}"),
            Self::NotAuthorized(status) => {
                let reason = match status {
                    CNAuthorizationStatus::NotDetermined => {
                        "access has not been requested yet; call request_access first"
                    }
                    CNAuthorizationStatus::Denied => "the user denied access",
                    CNAuthorizationStatus::Restricted => "access is restricted on this device",
                    _ => "access has not been granted",
                };
                write!(f, "contacts access is not authorized ({status:?}): {reason}")
            }
        }
    }
}

impl std::error::Error for ContactsError {}

impl ContactsError {
    pub(crate) unsafe fn from_error_ptr(error_ptr: *mut core::ffi::c_char, fallback: &str) -> Self {
        if error_ptr.is_null() {
            return Self::OperationFailed(fallback.to_owned());
        }

        let message = CStr::from_ptr(error_ptr).to_string_lossy().into_owned();
        ffi::core::cn_string_free(error_ptr);
        Self::from_bridge_message(message)
    }

    pub(crate) fn from_bridge_message(message: String) -> Self {
        match serde_json::from_str::<NSErrorInfo>(&message) {
            Ok(payload)
                if payload.domain == BRIDGE_ERROR_DOMAIN && payload.code == BRIDGE_TIMED_OUT =>
            {
                Self::TimedOut(payload.message)
            }
            Ok(payload) => Self::Framework(payload),
            Err(_) => Self::OperationFailed(message),
        }
    }
}

const BRIDGE_ERROR_DOMAIN: &str = "contacts-rs";
const BRIDGE_TIMED_OUT: i64 = -2;

#[cfg(test)]
mod tests {
    use super::*;

    fn framework_error() -> NSErrorInfo {
        NSErrorInfo {
            domain: "CNErrorDomain".to_owned(),
            code: CNErrorCode::AuthorizationDenied.raw_value(),
            message: "denied".to_owned(),
        }
    }

    #[test]
    fn authorization_status_maps_known_framework_values() {
        assert_eq!(CNAuthorizationStatus::from_raw(0), CNAuthorizationStatus::NotDetermined);
        assert_eq!(CNAuthorizationStatus::from_raw(1), CNAuthorizationStatus::Restricted);
        assert_eq!(CNAuthorizationStatus::from_raw(2), CNAuthorizationStatus::Denied);
        assert_eq!(CNAuthorizationStatus::from_raw(3), CNAuthorizationStatus::Authorized);
        assert_eq!(CNAuthorizationStatus::from_raw(4), CNAuthorizationStatus::Limited);
    }

    #[test]
    fn authorization_status_preserves_unknown_values() {
        assert_eq!(CNAuthorizationStatus::from_raw(99), CNAuthorizationStatus::Unknown(99));
    }

    #[test]
    fn authorization_status_detects_authorized_states() {
        assert!(!CNAuthorizationStatus::Denied.is_authorized());
        assert!(CNAuthorizationStatus::Authorized.is_authorized());
        assert!(CNAuthorizationStatus::Limited.is_authorized());
    }

    #[test]
    fn only_authorized_states_pass_the_store_access_gate() {
        for status in [CNAuthorizationStatus::Authorized, CNAuthorizationStatus::Limited] {
            assert_eq!(status.ensure_authorized(), Ok(()));
        }
        for status in [
            CNAuthorizationStatus::NotDetermined,
            CNAuthorizationStatus::Restricted,
            CNAuthorizationStatus::Denied,
            CNAuthorizationStatus::Unknown(99),
        ] {
            assert_eq!(
                status.ensure_authorized(),
                Err(ContactsError::NotAuthorized(status))
            );
        }
    }

    #[test]
    fn error_code_round_trips_selected_values() {
        for error_code in [
            CNErrorCode::CommunicationError,
            CNErrorCode::AuthorizationDenied,
            CNErrorCode::RecordDoesNotExist,
            CNErrorCode::VCardMalformed,
            CNErrorCode::Unknown(999),
        ] {
            assert_eq!(CNErrorCode::from_raw(error_code.raw_value()), error_code);
        }
    }

    #[test]
    fn ns_error_info_display_includes_message_code_and_domain() {
        assert_eq!(framework_error().to_string(), "denied (100) [CNErrorDomain]");
    }

    #[test]
    fn bridge_messages_keep_domain_and_code() {
        let error = ContactsError::from_bridge_message(
            r#"{"domain":"CNErrorDomain","code":100,"message":"denied"}"#.to_owned(),
        );
        assert_eq!(error, ContactsError::Framework(framework_error()));
        assert!(
            matches!(&error, ContactsError::Framework(info) if CNErrorCode::from_raw(info.code) == CNErrorCode::AuthorizationDenied)
        );

        let timeout = ContactsError::from_bridge_message(
            r#"{"domain":"contacts-rs","code":-2,"message":"prompt still showing"}"#.to_owned(),
        );
        assert_eq!(
            timeout,
            ContactsError::TimedOut("prompt still showing".to_owned())
        );

        let plain = ContactsError::from_bridge_message("not json".to_owned());
        assert_eq!(plain, ContactsError::OperationFailed("not json".to_owned()));
    }

    #[test]
    fn contacts_error_display_formats_each_variant() {
        assert_eq!(
            ContactsError::InvalidArgument("bad input".to_owned()).to_string(),
            "invalid argument: bad input"
        );
        assert_eq!(
            ContactsError::Framework(framework_error()).to_string(),
            "Contacts.framework error: denied (100) [CNErrorDomain]"
        );
        assert_eq!(
            ContactsError::OperationFailed("bridge failed".to_owned()).to_string(),
            "contacts operation failed: bridge failed"
        );
        assert_eq!(
            ContactsError::TimedOut("prompt".to_owned()).to_string(),
            "contacts operation timed out: prompt"
        );
        assert_eq!(
            ContactsError::NotAuthorized(CNAuthorizationStatus::NotDetermined).to_string(),
            "contacts access is not authorized (NotDetermined): access has not been requested yet; call request_access first"
        );
        assert_eq!(
            ContactsError::NotAuthorized(CNAuthorizationStatus::Denied).to_string(),
            "contacts access is not authorized (Denied): the user denied access"
        );
        assert_eq!(
            ContactsError::NotAuthorized(CNAuthorizationStatus::Restricted).to_string(),
            "contacts access is not authorized (Restricted): access is restricted on this device"
        );
        assert_eq!(
            ContactsError::NotAuthorized(CNAuthorizationStatus::Unknown(7)).to_string(),
            "contacts access is not authorized (Unknown(7)): access has not been granted"
        );
    }
}
