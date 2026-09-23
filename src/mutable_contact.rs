//! Mutable contact builders and conversion helpers.

use core::fmt;

use serde::{Deserialize, Serialize};

use crate::contact::{CNContact, CNContactKey, CNContactType};
use crate::contact_relation::CNContactRelation;
use crate::private::Redacted;
use crate::properties::{
    CNDateComponents, CNInstantMessageAddress, CNLabeledValue, CNPhoneNumber, CNPostalAddress,
    CNSocialProfile,
};

/// Mutable Rust representation of `CNMutableContact`.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CNMutableContact {
    /// The identifier.
    pub identifier: Option<String>,
    /// The contact type.
    pub contact_type: Option<CNContactType>,
    /// The name prefix.
    pub name_prefix: Option<String>,
    /// The given name.
    pub given_name: Option<String>,
    /// The middle name.
    pub middle_name: Option<String>,
    /// The family name.
    pub family_name: Option<String>,
    /// The previous family name.
    pub previous_family_name: Option<String>,
    /// The name suffix.
    pub name_suffix: Option<String>,
    /// The nickname.
    pub nickname: Option<String>,
    /// The organization name.
    pub organization_name: Option<String>,
    /// The department name.
    pub department_name: Option<String>,
    /// The job title.
    pub job_title: Option<String>,
    /// The phonetic given name.
    pub phonetic_given_name: Option<String>,
    /// The phonetic middle name.
    pub phonetic_middle_name: Option<String>,
    /// The phonetic family name.
    pub phonetic_family_name: Option<String>,
    /// The phonetic organization name.
    pub phonetic_organization_name: Option<String>,
    /// The note.
    pub note: Option<String>,
    #[serde(default, with = "crate::private::serde_base64::option")]
    /// The image data.
    pub image_data: Option<Vec<u8>>,
    #[serde(default)]
    /// Whether to clear image data.
    pub clear_image_data: bool,
    /// The phone numbers.
    pub phone_numbers: Option<Vec<CNLabeledValue<CNPhoneNumber>>>,
    /// The email addresses.
    pub email_addresses: Option<Vec<CNLabeledValue<String>>>,
    /// The postal addresses.
    pub postal_addresses: Option<Vec<CNLabeledValue<CNPostalAddress>>>,
    /// The dates.
    pub dates: Option<Vec<CNLabeledValue<CNDateComponents>>>,
    /// The URL addresses.
    pub url_addresses: Option<Vec<CNLabeledValue<String>>>,
    /// The contact relations.
    pub contact_relations: Option<Vec<CNLabeledValue<CNContactRelation>>>,
    /// The social profiles.
    pub social_profiles: Option<Vec<CNLabeledValue<CNSocialProfile>>>,
    /// The instant message addresses.
    pub instant_message_addresses: Option<Vec<CNLabeledValue<CNInstantMessageAddress>>>,
    /// The birthday.
    pub birthday: Option<CNDateComponents>,
    #[serde(default)]
    /// Whether to clear birthday.
    pub clear_birthday: bool,
    /// The non-Gregorian birthday.
    pub non_gregorian_birthday: Option<CNDateComponents>,
    #[serde(default)]
    /// Whether to clear non-Gregorian birthday.
    pub clear_non_gregorian_birthday: bool,
}

impl CNMutableContact {
    /// Creates a new `CNMutableContact`.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the identifier.
    pub fn with_identifier(mut self, value: impl Into<String>) -> Self {
        self.identifier = Some(value.into());
        self
    }

    /// Sets the given name.
    pub fn with_given_name(mut self, value: impl Into<String>) -> Self {
        self.given_name = Some(value.into());
        self
    }

    /// Sets the family name.
    pub fn with_family_name(mut self, value: impl Into<String>) -> Self {
        self.family_name = Some(value.into());
        self
    }

    /// Sets the organization name.
    pub fn with_organization_name(mut self, value: impl Into<String>) -> Self {
        self.organization_name = Some(value.into());
        self
    }

    /// Sets the note.
    pub fn with_note(mut self, value: impl Into<String>) -> Self {
        self.note = Some(value.into());
        self
    }

    /// Sets the phone numbers.
    pub fn with_phone_numbers(mut self, values: Vec<CNLabeledValue<CNPhoneNumber>>) -> Self {
        self.phone_numbers = Some(values);
        self
    }

    /// Sets the email addresses.
    pub fn with_email_addresses(mut self, values: Vec<CNLabeledValue<String>>) -> Self {
        self.email_addresses = Some(values);
        self
    }

    /// Sets the postal addresses.
    pub fn with_postal_addresses(mut self, values: Vec<CNLabeledValue<CNPostalAddress>>) -> Self {
        self.postal_addresses = Some(values);
        self
    }

    /// Sets the contact relations.
    pub fn with_contact_relations(
        mut self,
        values: Vec<CNLabeledValue<CNContactRelation>>,
    ) -> Self {
        self.contact_relations = Some(values);
        self
    }

    /// Sets the social profiles.
    pub fn with_social_profiles(mut self, values: Vec<CNLabeledValue<CNSocialProfile>>) -> Self {
        self.social_profiles = Some(values);
        self
    }

    /// Sets the instant message addresses.
    pub fn with_instant_message_addresses(
        mut self,
        values: Vec<CNLabeledValue<CNInstantMessageAddress>>,
    ) -> Self {
        self.instant_message_addresses = Some(values);
        self
    }

    /// Sets the birthday.
    pub fn with_birthday(mut self, value: CNDateComponents) -> Self {
        self.birthday = Some(value);
        self.clear_birthday = false;
        self
    }

    /// Clears the birthday.
    pub fn clear_birthday(mut self) -> Self {
        self.birthday = None;
        self.clear_birthday = true;
        self
    }

    /// Sets the non-Gregorian birthday.
    pub fn with_non_gregorian_birthday(mut self, value: CNDateComponents) -> Self {
        self.non_gregorian_birthday = Some(value);
        self.clear_non_gregorian_birthday = false;
        self
    }

    /// Clears the non-Gregorian birthday.
    pub fn clear_non_gregorian_birthday(mut self) -> Self {
        self.non_gregorian_birthday = None;
        self.clear_non_gregorian_birthday = true;
        self
    }

    /// Sets the image data.
    pub fn with_image_data(mut self, value: Vec<u8>) -> Self {
        self.image_data = Some(value);
        self.clear_image_data = false;
        self
    }

    /// Clears the image data.
    pub fn clear_image_data(mut self) -> Self {
        self.image_data = None;
        self.clear_image_data = true;
        self
    }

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
            self.identifier
                .clone()
                .unwrap_or_else(|| "<new contact>".to_owned())
        }
    }
}

impl fmt::Debug for CNMutableContact {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CNMutableContact")
            .field("identifier", &self.identifier)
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
            .field("clear_image_data", &self.clear_image_data)
            .field(
                "phone_numbers",
                &Redacted::optional_list(self.phone_numbers.as_ref()),
            )
            .field(
                "email_addresses",
                &Redacted::optional_list(self.email_addresses.as_ref()),
            )
            .field(
                "postal_addresses",
                &Redacted::optional_list(self.postal_addresses.as_ref()),
            )
            .field("dates", &Redacted::optional_list(self.dates.as_ref()))
            .field(
                "url_addresses",
                &Redacted::optional_list(self.url_addresses.as_ref()),
            )
            .field(
                "contact_relations",
                &Redacted::optional_list(self.contact_relations.as_ref()),
            )
            .field(
                "social_profiles",
                &Redacted::optional_list(self.social_profiles.as_ref()),
            )
            .field(
                "instant_message_addresses",
                &Redacted::optional_list(self.instant_message_addresses.as_ref()),
            )
            .field("birthday", &Redacted::option(self.birthday.as_ref()))
            .field("clear_birthday", &self.clear_birthday)
            .field(
                "non_gregorian_birthday",
                &Redacted::option(self.non_gregorian_birthday.as_ref()),
            )
            .field(
                "clear_non_gregorian_birthday",
                &self.clear_non_gregorian_birthday,
            )
            .finish()
    }
}

impl From<CNContact> for CNMutableContact {
    fn from(value: CNContact) -> Self {
        let fetched_keys = value.fetched_keys;
        let fetched = |key: CNContactKey| fetched_keys.contains(&key);
        Self {
            identifier: Some(value.identifier),
            contact_type: value
                .contact_type
                .filter(|_| fetched(CNContactKey::ContactType)),
            name_prefix: value
                .name_prefix
                .filter(|_| fetched(CNContactKey::NamePrefix)),
            given_name: value
                .given_name
                .filter(|_| fetched(CNContactKey::GivenName)),
            middle_name: value
                .middle_name
                .filter(|_| fetched(CNContactKey::MiddleName)),
            family_name: value
                .family_name
                .filter(|_| fetched(CNContactKey::FamilyName)),
            previous_family_name: value
                .previous_family_name
                .filter(|_| fetched(CNContactKey::PreviousFamilyName)),
            name_suffix: value
                .name_suffix
                .filter(|_| fetched(CNContactKey::NameSuffix)),
            nickname: value.nickname.filter(|_| fetched(CNContactKey::Nickname)),
            organization_name: value
                .organization_name
                .filter(|_| fetched(CNContactKey::OrganizationName)),
            department_name: value
                .department_name
                .filter(|_| fetched(CNContactKey::DepartmentName)),
            job_title: value.job_title.filter(|_| fetched(CNContactKey::JobTitle)),
            phonetic_given_name: value
                .phonetic_given_name
                .filter(|_| fetched(CNContactKey::PhoneticGivenName)),
            phonetic_middle_name: value
                .phonetic_middle_name
                .filter(|_| fetched(CNContactKey::PhoneticMiddleName)),
            phonetic_family_name: value
                .phonetic_family_name
                .filter(|_| fetched(CNContactKey::PhoneticFamilyName)),
            phonetic_organization_name: value
                .phonetic_organization_name
                .filter(|_| fetched(CNContactKey::PhoneticOrganizationName)),
            note: value.note.filter(|_| fetched(CNContactKey::Note)),
            image_data: value
                .image_data
                .filter(|_| fetched(CNContactKey::ImageData)),
            clear_image_data: false,
            phone_numbers: fetched(CNContactKey::PhoneNumbers).then_some(value.phone_numbers),
            email_addresses: fetched(CNContactKey::EmailAddresses).then_some(value.email_addresses),
            postal_addresses: fetched(CNContactKey::PostalAddresses)
                .then_some(value.postal_addresses),
            dates: fetched(CNContactKey::Dates).then_some(value.dates),
            url_addresses: fetched(CNContactKey::UrlAddresses).then_some(value.url_addresses),
            contact_relations: fetched(CNContactKey::ContactRelations)
                .then_some(value.contact_relations),
            social_profiles: fetched(CNContactKey::SocialProfiles).then_some(value.social_profiles),
            instant_message_addresses: fetched(CNContactKey::InstantMessageAddresses)
                .then_some(value.instant_message_addresses),
            birthday: value.birthday.filter(|_| fetched(CNContactKey::Birthday)),
            clear_birthday: false,
            non_gregorian_birthday: value
                .non_gregorian_birthday
                .filter(|_| fetched(CNContactKey::NonGregorianBirthday)),
            clear_non_gregorian_birthday: false,
        }
    }
}
