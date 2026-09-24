#![cfg(feature = "async")]

mod common;

use std::time::Duration;

use contacts::async_api::AsyncCNContactStore;
use contacts::contact::CNContactKey;
use contacts::fetch_request::CNContactFetchRequest;
use contacts::store::{CNContactStore, CNEntityType};
use contacts::{CNAuthorizationStatus, ContactsError};

// ============================================================================
// RequestAccessFuture
// ============================================================================

/// Happy path: when access is already authorized `request_access` resolves to
/// `Ok(true)`.  On headless CI this is skipped gracefully.
#[test]
fn request_access_resolves_when_authorized() {
    if !CNContactStore::authorization_status().is_authorized() {
        eprintln!("SKIP: contacts not authorized on this machine");
        return;
    }

    let result =
        pollster::block_on(AsyncCNContactStore::request_access(CNEntityType::Contacts));
    match result {
        Ok(granted) => assert!(granted, "expected granted=true when already authorized"),
        Err(e) => panic!("unexpected error from request_access: {e}"),
    }
}

/// The future must be Send so it can be moved across executor threads.
#[test]
fn request_access_future_is_send() {
    fn assert_send<T: Send>() {}
    assert_send::<contacts::async_api::RequestAccessFuture>();
}

// ============================================================================
// EnumerateContactsFuture
// ============================================================================

/// Happy path: when authorized, `enumerate_contacts` collects results into a Vec.
#[test]
fn enumerate_contacts_resolves_when_authorized() {
    if !CNContactStore::authorization_status().is_authorized() {
        eprintln!("SKIP: contacts not authorized on this machine");
        return;
    }

    let store = CNContactStore::new().expect("CNContactStore::new failed");
    let request = CNContactFetchRequest::new([CNContactKey::GivenName, CNContactKey::FamilyName]);

    let result =
        pollster::block_on(AsyncCNContactStore::enumerate_contacts(&store, &request));
    assert!(result.is_ok(), "enumerate_contacts failed: {result:?}");
}

/// Limit variant: result length must not exceed the limit.
#[test]
fn enumerate_contacts_limited_respects_limit() {
    if !CNContactStore::authorization_status().is_authorized() {
        eprintln!("SKIP: contacts not authorized on this machine");
        return;
    }

    let store = CNContactStore::new().expect("CNContactStore::new failed");
    let request = CNContactFetchRequest::new([CNContactKey::GivenName]);

    let contacts = pollster::block_on(AsyncCNContactStore::enumerate_contacts_limited(
        &store, &request, 2,
    ))
    .expect("enumerate_contacts_limited failed");
    assert!(
        contacts.len() <= 2,
        "limit not respected: got {} contacts",
        contacts.len()
    );
}

/// The future must be Send.
#[test]
fn enumerate_contacts_future_is_send() {
    fn assert_send<T: Send>() {}
    assert_send::<contacts::async_api::EnumerateContactsFuture>();
}

#[test]
fn enumerate_contacts_fails_fast_unless_authorized() {
    let status = CNContactStore::authorization_status();
    let result = common::finish_within(Duration::from_secs(60), || {
        let store = CNContactStore::new().expect("CNContactStore::new failed");
        let request = CNContactFetchRequest::new([CNContactKey::GivenName]);
        pollster::block_on(AsyncCNContactStore::enumerate_contacts(&store, &request))
            .map(|contacts| contacts.len())
    });

    if status.is_authorized() {
        assert!(result.is_ok(), "enumerate_contacts failed while authorized: {result:?}");
    } else {
        assert_eq!(result, Err(ContactsError::NotAuthorized(status)));
    }
}

/// Same denial-path check for `request_access`.
#[test]
fn request_access_when_not_authorized() {
    let status = CNContactStore::authorization_status();
    if !matches!(
        status,
        CNAuthorizationStatus::Denied | CNAuthorizationStatus::Restricted
    ) {
        eprintln!("SKIP: contacts access is {status:?}, not denied or restricted");
        return;
    }

    let result = pollster::block_on(AsyncCNContactStore::request_access(CNEntityType::Contacts));
    assert!(
        !matches!(result, Ok(true)),
        "request_access must not report access granted while it is {status:?}: {result:?}"
    );
}
