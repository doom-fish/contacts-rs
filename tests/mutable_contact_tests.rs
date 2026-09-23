mod common;

#[test]
fn builder_sets_expected_fields() {
    let contact = common::sample_mutable_contact();
    assert_eq!(contact.display_name(), "Taylor Appleseed");
    assert!(contact.note.as_deref().unwrap().contains("tests"));
    assert_eq!(contact.phone_numbers.as_ref().unwrap().len(), 1);
}

#[test]
fn clear_flags_can_be_enabled() {
    let contact = common::sample_mutable_contact()
        .clear_birthday()
        .clear_image_data();
    assert!(contact.clear_birthday);
    assert!(contact.clear_image_data);
}

#[test]
fn converting_a_partially_fetched_contact_marks_only_fetched_fields() {
    use contacts::prelude::*;

    let contact: CNContact = serde_json::from_value(serde_json::json!({
        "identifier": "partial",
        "fetchedKeys": ["givenName", "familyName", "emailAddresses"],
        "givenName": "Taylor",
        "familyName": "Appleseed",
        "note": "never fetched",
        "emailAddresses": [{"label": "home", "value": "taylor@example.com"}]
    }))
    .expect("contact JSON should deserialize");

    let mutable = CNMutableContact::from(contact);

    assert_eq!(mutable.identifier.as_deref(), Some("partial"));
    assert_eq!(mutable.given_name.as_deref(), Some("Taylor"));
    assert_eq!(mutable.family_name.as_deref(), Some("Appleseed"));
    assert_eq!(mutable.email_addresses.as_ref().map(Vec::len), Some(1));
    assert!(mutable.note.is_none());
    assert!(mutable.phone_numbers.is_none());
    assert!(mutable.postal_addresses.is_none());
    assert!(mutable.dates.is_none());
    assert!(mutable.url_addresses.is_none());
    assert!(mutable.contact_relations.is_none());
    assert!(mutable.social_profiles.is_none());
    assert!(mutable.instant_message_addresses.is_none());
    assert!(mutable.birthday.is_none());

    let payload = serde_json::to_value(&mutable).expect("mutable contact should serialize");
    assert!(payload["phoneNumbers"].is_null());
    assert!(payload["postalAddresses"].is_null());
    assert!(payload["note"].is_null());
}

#[test]
fn fetched_empty_lists_stay_present_so_an_update_can_clear_them() {
    use contacts::prelude::*;

    let contact: CNContact = serde_json::from_value(serde_json::json!({
        "identifier": "cleared",
        "fetchedKeys": ["phoneNumbers"],
        "phoneNumbers": []
    }))
    .expect("contact JSON should deserialize");

    let mutable = CNMutableContact::from(contact);

    assert_eq!(mutable.phone_numbers, Some(Vec::new()));
    assert!(mutable.email_addresses.is_none());
}

#[test]
fn mutable_contact_debug_redacts_personal_data() {
    let debug = format!(
        "{:?}",
        common::sample_mutable_contact().with_image_data(vec![9; 16])
    );

    for secret in [
        "Taylor",
        "Appleseed",
        "Example Incorporated",
        "Created by contacts-rs tests",
        "555-0100",
        "taylor@example.com",
        "Jordan Rivers",
    ] {
        assert!(!debug.contains(secret), "{secret} leaked into {debug}");
    }
    assert!(debug.contains("<16 bytes redacted>"), "{debug}");
    assert!(debug.contains("phone_numbers: <1 redacted>"), "{debug}");
}
