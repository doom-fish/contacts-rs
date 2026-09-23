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
