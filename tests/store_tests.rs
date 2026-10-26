mod common;

use std::time::Duration;

use contacts::prelude::*;

#[test]
fn request_access_waits_as_long_as_the_caller_chooses() {
    if CNContactStore::authorization_status() != CNAuthorizationStatus::Authorized {
        eprintln!("SKIP: request_access could show a prompt unless access is already authorized");
        return;
    }

    let granted = CNContactStore::request_access(Some(Duration::from_secs(30)))
        .expect("an authorized store answers well within the timeout");
    assert!(granted);
    let granted = CNContactStore::request_access_for_entity_type(CNEntityType::Contacts, None)
        .expect("waiting without a timeout returns the decided status");
    assert!(granted);
}

#[test]
fn authorization_status_smoke() {
    assert_eq!(
        CNContactStore::authorization_status(),
        CNContactStore::authorization_status_for_entity_type(CNEntityType::Contacts)
    );
}

#[test]
fn store_calls_fail_fast_without_prompting_unless_authorized() {
    let status = CNContactStore::authorization_status();
    if status.is_authorized() {
        eprintln!("SKIP: Contacts access is authorized, so the unauthorized path cannot run");
        return;
    }

    let results = common::finish_within(Duration::from_secs(60), || {
        let store = CNContactStore::new().expect("CNContactStore::new failed");
        let request = CNContactFetchRequest::new([CNContactKey::GivenName]);
        let keys = [CNContactKey::GivenName];
        [
            (
                "default_container_identifier",
                store.default_container_identifier().map(drop),
            ),
            (
                "current_history_token",
                store.current_history_token().map(drop),
            ),
            ("groups", store.groups().map(drop)),
            ("containers", store.containers().map(drop)),
            (
                "enumerate_contacts",
                store.enumerate_contacts(&request).map(drop),
            ),
            (
                "enumerate_contacts_limited",
                store.enumerate_contacts_limited(&request, 1).map(drop),
            ),
            ("contacts_result", store.contacts_result(&request).map(drop)),
            ("fetch_contacts", store.fetch_contacts(&request).map(drop)),
            (
                "fetch_mutable_contacts",
                store.fetch_mutable_contacts(&request).map(drop),
            ),
            (
                "unified_contact",
                store
                    .unified_contact("contacts-rs-missing", &keys)
                    .map(drop),
            ),
            (
                "unified_mutable_contact",
                store
                    .unified_mutable_contact("contacts-rs-missing", &keys)
                    .map(drop),
            ),
            (
                "unified_me_contact",
                store.unified_me_contact(&keys).map(drop),
            ),
            (
                "fetch_change_history",
                store
                    .fetch_change_history(&CNChangeHistoryFetchRequest::new())
                    .map(drop),
            ),
            (
                "execute_save_request",
                store.execute_save_request(&CNSaveRequest::new()),
            ),
        ]
    });

    for (call, result) in results {
        assert_eq!(result, Err(ContactsError::NotAuthorized(status)), "{call}");
    }
}

#[test]
fn authorized_store_reads_pass_the_access_gate() {
    if !CNContactStore::authorization_status().is_authorized() {
        eprintln!("SKIP: Contacts access is not authorized for this process");
        return;
    }
    let store = CNContactStore::new().expect("CNContactStore::new failed");

    assert!(store.default_container_identifier().is_ok());
    assert!(store.containers().is_ok());
    assert!(store.groups().is_ok());
    assert!(store.current_history_token().is_ok());
}

#[test]
fn save_request_builders_capture_operations() {
    let mut request = CNSaveRequest::new();
    request
        .add_contact(common::sample_mutable_contact(), None)
        .delete_contact_by_identifier("contact-id")
        .add_group(CNMutableGroup::new().with_name("Friends"), None)
        .add_member("contact-id", "group-id")
        .add_subgroup("child-group", "parent-group");

    assert_eq!(request.operations.len(), 5);
}

#[test]
fn descriptor_fetches_read_only_the_keys_contacts_fetched() {
    if !CNContactStore::authorization_status().is_authorized() {
        eprintln!("SKIP: Contacts access is not authorized for this process");
        return;
    }
    let store = CNContactStore::new().expect("CNContactStore::new failed");

    for descriptor in [
        CNAdditionalKeyDescriptor::VCardRequiredKeys,
        CNAdditionalKeyDescriptor::ComparatorKeys,
        CNContactFormatter::descriptor_for_required_keys_for_style(
            CNContactFormatterStyle::FullName,
        ),
    ] {
        let request =
            CNContactFetchRequest::new([CNContactKey::GivenName]).with_descriptor(descriptor);
        let contacts = store
            .enumerate_contacts_limited(&request, 5)
            .expect("descriptor fetches must not raise CNPropertyNotFetchedException");
        for contact in contacts {
            assert!(contact.is_key_available(CNContactKey::GivenName));
            if !contact.is_key_available(CNContactKey::Note) {
                assert!(contact.note.is_none());
            }
            if !contact.is_key_available(CNContactKey::PhoneNumbers) {
                assert_eq!(
                    contact.phone_numbers,
                    [] as [contacts::CNLabeledValue<contacts::CNPhoneNumber>; 0]
                );
            }
        }
    }
}

#[test]
fn unified_me_contact_survives_the_autoreleased_error_path() {
    if !CNContactStore::authorization_status().is_authorized() {
        eprintln!("SKIP: Contacts access is not authorized for this process");
        return;
    }
    let store = CNContactStore::new().expect("CNContactStore::new failed");

    for _ in 0..3 {
        let me = store
            .unified_me_contact(&[CNContactKey::GivenName])
            .expect("a missing Me card is reported as None");
        if let Some(contact) = me {
            assert!(contact.is_key_available(CNContactKey::GivenName));
        }
    }
}

#[test]
fn change_history_fetch_uses_the_autoreleasing_error_pointer() {
    if !CNContactStore::authorization_status().is_authorized() {
        eprintln!("SKIP: Contacts access is not authorized for this process");
        return;
    }
    let store = CNContactStore::new().expect("CNContactStore::new failed");
    let token = store
        .current_history_token()
        .expect("history token should decode")
        .expect("an authorized store has a history token");

    let result = store
        .fetch_change_history(&CNChangeHistoryFetchRequest::new().with_starting_token(token))
        .expect("fetching changes since the current token should succeed");
    assert_ne!(result.current_history_token, [] as [u8; 0]);
}
