#![allow(clippy::unsafe_derive_deserialize)]
//! Contact snapshots, keys, and item-provider helpers.

use core::fmt;

use serde::{Deserialize, Serialize};

use crate::contact_relation::CNContactRelation;
use crate::error::ContactsError;
use crate::fetch_request::CNAdditionalKeyDescriptor;
use crate::ffi;
use crate::private::{
    cstring_from_str, decode_base64_string, encode_base64_bytes, json_cstring, parse_json_ptr,
    take_required_string, Redacted,
};
use crate::properties::{
    CNDateComponents, CNInstantMessageAddress, CNLabeledValue, CNPhoneNumber, CNPostalAddress,
    CNSocialProfile,
};

/// Corresponds to `CNContactType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CNContactType {
    /// The person type.
    Person,
    /// The organization type.
    Organization,
}

/// Corresponds to `CNContactSortOrder`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum CNContactSortOrder {
    #[default]
    /// The none order.
    None,
    /// The user default order.
    UserDefault,
    /// The given name order.
    GivenName,
    /// The family name order.
    FamilyName,
}

impl CNContactSortOrder {
    pub(crate) const fn from_raw(raw: i32) -> Self {
        match raw {
            1 => Self::UserDefault,
            2 => Self::GivenName,
            3 => Self::FamilyName,
            _ => Self::None,
        }
    }
}

/// Contact keys available via `CNContact`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CNContactKey {
    /// The identifier key.
    Identifier,
    /// The contact type key.
    ContactType,
    /// The naMe prefix key.
    NamePrefix,
    /// The given name key.
    GivenName,
    /// The middle name key.
    MiddleName,
    /// The family name key.
    FamilyName,
    /// The previous family name key.
    PreviousFamilyName,
    /// The naMe suffix key.
    NameSuffix,
    /// The nickname key.
    Nickname,
    /// The organization name key.
    OrganizationName,
    /// The department name key.
    DepartmentName,
    /// The job title key.
    JobTitle,
    /// The phonetic given name key.
    PhoneticGivenName,
    /// The phonetic middle name key.
    PhoneticMiddleName,
    /// The phonetic family name key.
    PhoneticFamilyName,
    /// The phonetic organization name key.
    PhoneticOrganizationName,
    /// The note key.
    Note,
    /// The image data key.
    ImageData,
    /// The thumbnail image data key.
    ThumbnailImageData,
    /// The image data available key.
    ImageDataAvailable,
    /// The phone numbers key.
    PhoneNumbers,
    /// The email addresses key.
    EmailAddresses,
    /// The postal addresses key.
    PostalAddresses,
    /// The dates key.
    Dates,
    /// The url addresses key.
    UrlAddresses,
    /// The contact relations key.
    ContactRelations,
    /// The social profiles key.
    SocialProfiles,
    /// The instant message addresses key.
    InstantMessageAddresses,
    /// The birthday key.
    Birthday,
    /// The non gregorian birthday key.
    NonGregorianBirthday,
}

impl CNContactKey {
    /// Returns all supported values.
    pub fn all_supported() -> Vec<Self> {
        vec![
            Self::Identifier,
            Self::ContactType,
            Self::NamePrefix,
            Self::GivenName,
            Self::MiddleName,
            Self::FamilyName,
            Self::PreviousFamilyName,
            Self::NameSuffix,
            Self::Nickname,
            Self::OrganizationName,
            Self::DepartmentName,
            Self::JobTitle,
            Self::PhoneticGivenName,
            Self::PhoneticMiddleName,
            Self::PhoneticFamilyName,
            Self::PhoneticOrganizationName,
            Self::Note,
            Self::ImageData,
            Self::ThumbnailImageData,
            Self::ImageDataAvailable,
            Self::PhoneNumbers,
            Self::EmailAddresses,
            Self::PostalAddresses,
            Self::Dates,
            Self::UrlAddresses,
            Self::ContactRelations,
            Self::SocialProfiles,
            Self::InstantMessageAddresses,
            Self::Birthday,
            Self::NonGregorianBirthday,
        ]
    }
}

/// Safe value snapshot for `CNContact`.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CNContact {
    /// The identifier.
    pub identifier: String,
    #[serde(default)]
    /// The fetched keys.
    pub fetched_keys: Vec<CNContactKey>,
    #[serde(default)]
    /// The contact type.
    pub contact_type: Option<CNContactType>,
    #[serde(default)]
    /// The name prefix.
    pub name_prefix: Option<String>,
    #[serde(default)]
    /// The given name.
    pub given_name: Option<String>,
    #[serde(default)]
    /// The middle name.
    pub middle_name: Option<String>,
    #[serde(default)]
    /// The family name.
    pub family_name: Option<String>,
    #[serde(default)]
    /// The previous family name.
    pub previous_family_name: Option<String>,
    #[serde(default)]
    /// The name suffix.
    pub name_suffix: Option<String>,
    #[serde(default)]
    /// The nickname.
    pub nickname: Option<String>,
    #[serde(default)]
    /// The organization name.
    pub organization_name: Option<String>,
    #[serde(default)]
    /// The department name.
    pub department_name: Option<String>,
    #[serde(default)]
    /// The job title.
    pub job_title: Option<String>,
    #[serde(default)]
    /// The phonetic given name.
    pub phonetic_given_name: Option<String>,
    #[serde(default)]
    /// The phonetic middle name.
    pub phonetic_middle_name: Option<String>,
    #[serde(default)]
    /// The phonetic family name.
    pub phonetic_family_name: Option<String>,
    #[serde(default)]
    /// The phonetic organization name.
    pub phonetic_organization_name: Option<String>,
    #[serde(default)]
    /// The note.
    pub note: Option<String>,
    #[serde(default, with = "crate::private::serde_base64::option")]
    /// The image data.
    pub image_data: Option<Vec<u8>>,
    #[serde(default, with = "crate::private::serde_base64::option")]
    /// The thumbnail image data.
    pub thumbnail_image_data: Option<Vec<u8>>,
    #[serde(default)]
    /// The image data available.
    pub image_data_available: Option<bool>,
    #[serde(default)]
    /// The phone numbers.
    pub phone_numbers: Vec<CNLabeledValue<CNPhoneNumber>>,
    #[serde(default)]
    /// The email addresses.
    pub email_addresses: Vec<CNLabeledValue<String>>,
    #[serde(default)]
    /// The postal addresses.
    pub postal_addresses: Vec<CNLabeledValue<CNPostalAddress>>,
    #[serde(default)]
    /// The dates.
    pub dates: Vec<CNLabeledValue<CNDateComponents>>,
    #[serde(default)]
    /// The URL addresses.
    pub url_addresses: Vec<CNLabeledValue<String>>,
    #[serde(default)]
    /// The contact relations.
    pub contact_relations: Vec<CNLabeledValue<CNContactRelation>>,
    #[serde(default)]
    /// The social profiles.
    pub social_profiles: Vec<CNLabeledValue<CNSocialProfile>>,
    #[serde(default)]
    /// The instant message addresses.
    pub instant_message_addresses: Vec<CNLabeledValue<CNInstantMessageAddress>>,
    #[serde(default)]
    /// The birthday.
    pub birthday: Option<CNDateComponents>,
    #[serde(default)]
    /// The non-Gregorian birthday.
    pub non_gregorian_birthday: Option<CNDateComponents>,
}

impl fmt::Debug for CNContact {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CNContact")
            .field("identifier", &self.identifier)
            .field("fetched_keys", &self.fetched_keys)
            .field("contact_type", &self.contact_type)
            .field("name_prefix", &Redacted::option(self.name_prefix.as_ref()))
            .field("given_name", &Redacted::option(self.given_name.as_ref()))
            .field("middle_name", &Redacted::option(self.middle_name.as_ref()))
            .field("family_name", &Redacted::option(self.family_name.as_ref()))
            .field(
                "previous_family_name",
                &Redacted::option(self.previous_family_name.as_ref()),
            )
            .field("name_suffix", &Redacted::option(self.name_suffix.as_ref()))
            .field("nickname", &Redacted::option(self.nickname.as_ref()))
            .field(
                "organization_name",
                &Redacted::option(self.organization_name.as_ref()),
            )
            .field(
                "department_name",
                &Redacted::option(self.department_name.as_ref()),
            )
            .field("job_title", &Redacted::option(self.job_title.as_ref()))
            .field(
                "phonetic_given_name",
                &Redacted::option(self.phonetic_given_name.as_ref()),
            )
            .field(
                "phonetic_middle_name",
                &Redacted::option(self.phonetic_middle_name.as_ref()),
            )
            .field(
                "phonetic_family_name",
                &Redacted::option(self.phonetic_family_name.as_ref()),
            )
            .field(
                "phonetic_organization_name",
                &Redacted::option(self.phonetic_organization_name.as_ref()),
            )
            .field("note", &Redacted::option(self.note.as_ref()))
            .field("image_data", &Redacted::bytes(self.image_data.as_ref()))
            .field(
                "thumbnail_image_data",
                &Redacted::bytes(self.thumbnail_image_data.as_ref()),
            )
            .field("image_data_available", &self.image_data_available)
            .field("phone_numbers", &Redacted::list(&self.phone_numbers))
            .field("email_addresses", &Redacted::list(&self.email_addresses))
            .field("postal_addresses", &Redacted::list(&self.postal_addresses))
            .field("dates", &Redacted::list(&self.dates))
            .field("url_addresses", &Redacted::list(&self.url_addresses))
            .field(
                "contact_relations",
                &Redacted::list(&self.contact_relations),
            )
            .field("social_profiles", &Redacted::list(&self.social_profiles))
            .field(
                "instant_message_addresses",
                &Redacted::list(&self.instant_message_addresses),
            )
            .field("birthday", &Redacted::option(self.birthday.as_ref()))
            .field(
                "non_gregorian_birthday",
                &Redacted::option(self.non_gregorian_birthday.as_ref()),
            )
            .finish()
    }
}

impl CNContact {
    /// Returns a display name.
    pub fn display_name(&self) -> String {
        let given = self.given_name.as_deref().unwrap_or_default();
        let family = self.family_name.as_deref().unwrap_or_default();
        let combined = format!("{given} {family}").trim().to_owned();
        if !combined.is_empty() {
            combined
        } else if let Some(organization_name) = &self.organization_name {
            organization_name.clone()
        } else if let Some(nickname) = &self.nickname {
            nickname.clone()
        } else {
            self.identifier.clone()
        }
    }

    /// Returns whether the key is available.
    pub fn is_key_available(&self, key: CNContactKey) -> bool {
        key == CNContactKey::Identifier || self.fetched_keys.contains(&key)
    }

    /// Returns whether all keys are available.
    pub fn are_keys_available(&self, keys: &[CNContactKey]) -> bool {
        keys.iter().copied().all(|key| self.is_key_available(key))
    }

    /// Returns the localized string for the given key.
    pub fn localized_string_for_key(key: CNContactKey) -> Result<String, ContactsError> {
        let key_json = json_cstring(&key, "CNContactKey")?;
        let mut error = core::ptr::null_mut();
        let value = unsafe {
            ffi::properties::cn_contact_localized_string_for_key(key_json.as_ptr(), &raw mut error)
        };
        if value.is_null() {
            Err(unsafe {
                ContactsError::from_error_ptr(error, "CNContact.localizedString(forKey:) failed")
            })
        } else {
            unsafe { take_required_string(value, "CNContact.localizedString(forKey:)") }
        }
    }

    /// Returns the comparator-keys descriptor.
    pub fn descriptor_for_all_comparator_keys() -> CNAdditionalKeyDescriptor {
        CNAdditionalKeyDescriptor::ComparatorKeys
    }

    /// Returns readable item-provider type identifiers.
    pub fn readable_type_identifiers_for_item_provider() -> Result<Vec<String>, ContactsError> {
        let mut error = core::ptr::null_mut();
        let value = unsafe {
            ffi::contact::cn_contact_item_provider_readable_type_identifiers_json(&raw mut error)
        };
        if value.is_null() {
            Err(unsafe {
                ContactsError::from_error_ptr(
                    error,
                    "CNContact.readableTypeIdentifiersForItemProvider failed",
                )
            })
        } else {
            unsafe { parse_json_ptr(value, "CNContact.readableTypeIdentifiersForItemProvider") }
        }
    }

    /// Returns writable item-provider type identifiers.
    pub fn writable_type_identifiers_for_item_provider(
        &self,
    ) -> Result<Vec<String>, ContactsError> {
        let contact_json = json_cstring(self, "CNContact")?;
        let mut error = core::ptr::null_mut();
        let value = unsafe {
            ffi::contact::cn_contact_item_provider_writable_type_identifiers_json(
                contact_json.as_ptr(),
                &raw mut error,
            )
        };
        if value.is_null() {
            Err(unsafe {
                ContactsError::from_error_ptr(
                    error,
                    "CNContact.writableTypeIdentifiersForItemProvider failed",
                )
            })
        } else {
            unsafe { parse_json_ptr(value, "CNContact.writableTypeIdentifiersForItemProvider") }
        }
    }

    /// Returns item-provider data for the contact.
    pub fn item_provider_data(&self, type_identifier: &str) -> Result<Vec<u8>, ContactsError> {
        let contact_json = json_cstring(self, "CNContact")?;
        let type_identifier = cstring_from_str(type_identifier, "NSItemProvider type identifier")?;
        let mut error = core::ptr::null_mut();
        let value = unsafe {
            ffi::contact::cn_contact_item_provider_data_from_contact_json(
                contact_json.as_ptr(),
                type_identifier.as_ptr(),
                &raw mut error,
            )
        };
        if value.is_null() {
            Err(unsafe {
                ContactsError::from_error_ptr(
                    error,
                    "CNContact.loadData(withTypeIdentifier:) failed",
                )
            })
        } else {
            let base64 =
                unsafe { take_required_string(value, "CNContact.loadData(withTypeIdentifier:)") }?;
            decode_base64_string(&base64, "CNContact.loadData(withTypeIdentifier:)")
        }
    }

    /// Builds a contact from item-provider data.
    pub fn from_item_provider_data(
        data: &[u8],
        type_identifier: &str,
    ) -> Result<Self, ContactsError> {
        let base64_data =
            cstring_from_str(&encode_base64_bytes(data), "CNContact item-provider data")?;
        let type_identifier = cstring_from_str(type_identifier, "NSItemProvider type identifier")?;
        let mut error = core::ptr::null_mut();
        let value = unsafe {
            ffi::contact::cn_contact_from_item_provider_data_base64(
                base64_data.as_ptr(),
                type_identifier.as_ptr(),
                &raw mut error,
            )
        };
        if value.is_null() {
            Err(unsafe {
                ContactsError::from_error_ptr(
                    error,
                    "CNContact.object(withItemProviderData:typeIdentifier:) failed",
                )
            })
        } else {
            unsafe {
                parse_json_ptr(
                    value,
                    "CNContact.object(withItemProviderData:typeIdentifier:)",
                )
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn contact_from_value(value: serde_json::Value) -> CNContact {
        serde_json::from_value(value).unwrap()
    }

    #[test]
    fn contact_type_round_trips_through_json() {
        for contact_type in [CNContactType::Person, CNContactType::Organization] {
            let value = serde_json::to_value(contact_type).unwrap();
            let decoded: CNContactType = serde_json::from_value(value).unwrap();

            assert_eq!(decoded, contact_type);
        }
    }

    #[test]
    fn contact_sort_order_from_raw_maps_framework_values() {
        assert_eq!(CNContactSortOrder::from_raw(-1), CNContactSortOrder::None);
        assert_eq!(CNContactSortOrder::from_raw(1), CNContactSortOrder::UserDefault);
        assert_eq!(CNContactSortOrder::from_raw(2), CNContactSortOrder::GivenName);
        assert_eq!(CNContactSortOrder::from_raw(3), CNContactSortOrder::FamilyName);
    }

    #[test]
    fn display_name_prefers_given_and_family_name() {
        let contact = contact_from_value(json!({
            "identifier": "contact-1",
            "fetchedKeys": ["givenName", "familyName"],
            "givenName": "Taylor",
            "familyName": "Appleseed"
        }));

        assert_eq!(contact.display_name(), "Taylor Appleseed");
    }

    #[test]
    fn display_name_falls_back_to_organization_name() {
        let contact = contact_from_value(json!({
            "identifier": "contact-2",
            "fetchedKeys": ["organizationName"],
            "organizationName": "Example Incorporated"
        }));

        assert_eq!(contact.display_name(), "Example Incorporated");
    }

    #[test]
    fn display_name_falls_back_to_nickname() {
        let contact = contact_from_value(json!({
            "identifier": "contact-3",
            "fetchedKeys": ["nickname"],
            "nickname": "TJ"
        }));

        assert_eq!(contact.display_name(), "TJ");
    }

    #[test]
    fn display_name_falls_back_to_identifier() {
        let contact = contact_from_value(json!({
            "identifier": "contact-4"
        }));

        assert_eq!(contact.display_name(), "contact-4");
    }

    #[test]
    fn key_availability_checks_identifier_and_fetched_keys() {
        let contact = contact_from_value(json!({
            "identifier": "contact-5",
            "fetchedKeys": ["givenName", "familyName"]
        }));

        assert!(contact.is_key_available(CNContactKey::Identifier));
        assert!(contact.is_key_available(CNContactKey::GivenName));
        assert!(!contact.is_key_available(CNContactKey::EmailAddresses));
    }

    #[test]
    fn debug_output_redacts_personal_data() {
        let contact = contact_from_value(json!({
            "identifier": "contact-7",
            "fetchedKeys": ["givenName", "familyName", "note", "imageData", "phoneNumbers", "emailAddresses"],
            "givenName": "Taylor",
            "familyName": "Appleseed",
            "note": "met at the private dinner",
            "imageData": "AAECAw==",
            "phoneNumbers": [{"label": "mobile", "value": {"stringValue": "+1-555-0100"}}],
            "emailAddresses": [{"label": "home", "value": "taylor@example.com"}]
        }));

        let debug = format!("{contact:?}");

        for secret in [
            "Taylor",
            "Appleseed",
            "private dinner",
            "555-0100",
            "taylor@example.com",
            "AAECAw",
        ] {
            assert!(!debug.contains(secret), "{secret} leaked into {debug}");
        }
        assert!(debug.contains("contact-7"), "{debug}");
        assert!(debug.contains("<4 bytes redacted>"), "{debug}");
        assert!(debug.contains("phone_numbers: <1 redacted>"), "{debug}");
    }

    #[test]
    fn are_keys_available_requires_all_requested_keys() {
        let contact = contact_from_value(json!({
            "identifier": "contact-6",
            "fetchedKeys": ["givenName", "familyName"]
        }));

        assert!(contact.are_keys_available(&[CNContactKey::Identifier, CNContactKey::GivenName]));
        assert!(!contact.are_keys_available(&[
            CNContactKey::Identifier,
            CNContactKey::EmailAddresses,
        ]));
    }
}
