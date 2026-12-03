# contacts

Safe Rust bindings for Apple's [Contacts](https://developer.apple.com/documentation/contacts) framework on macOS.

> **Status:** every top-level `Contacts.framework` declaration has a Rust counterpart (see [COVERAGE_AUDIT.md](COVERAGE_AUDIT.md) for what that count measures); contacts, groups, containers, formatting, vCards and change history are bridged through Swift.

Requires macOS 13 or later and Rust 1.83 or later.

## Requirements

Build an `x86_64` macOS binary with a deployment target of macOS 13.0 or later. Rust builds
`x86_64` macOS binaries for macOS 10.12 by default. With that target, the binary loads the Swift runtime
through `@rpath` and stops at launch with an error such as
`Library not loaded: @rpath/libswiftCore.dylib`. Set `MACOSX_DEPLOYMENT_TARGET=13.0` in the
environment, or set it for the project in `.cargo/config.toml`:

```toml
[env]
MACOSX_DEPLOYMENT_TARGET = "13.0"
```

Cargo does not link the binary again when only this variable changes, so run `cargo clean`
after you set it.

## Installation

```toml
[dependencies]
contacts = "0.4"
```

## Quick start

```rust,no_run
use contacts::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let status = CNContactStore::authorization_status();
    println!("contacts authorization: {status:?}");

    if !status.is_authorized() {
        return Ok(());
    }

    let store = CNContactStore::new()?;
    let request = CNContactFetchRequest::new([
        CNContactKey::GivenName,
        CNContactKey::FamilyName,
        CNContactKey::OrganizationName,
        CNContactKey::EmailAddresses,
    ])
    .with_sort_order(CNContactSortOrder::GivenName)
    .with_descriptor(CNContactFormatter::descriptor_for_required_keys_for_style(
        CNContactFormatterStyle::FullName,
    ));

    for contact in store.enumerate_contacts_limited(&request, 5)? {
        let display_name = CNContactFormatter::string_from_contact(
            &contact,
            CNContactFormatterStyle::FullName,
        )?
        .unwrap_or_else(|| contact.display_name());
        println!("{display_name}");
    }

    Ok(())
}
```

## Async API

Enable the `async` feature for executor-agnostic `Future` wrappers over
`CNContactStore` completion-handler APIs:

```toml
[dependencies]
contacts = { version = "0.4", features = ["async"] }
```

```rust,no_run
use contacts::async_api::AsyncCNContactStore;
use contacts::store::CNEntityType;

async fn run() -> Result<(), Box<dyn std::error::Error>> {
    // Request access asynchronously
    let granted = AsyncCNContactStore::request_access(CNEntityType::Contacts).await?;
    println!("granted: {granted}");

    // Enumerate contacts asynchronously (collects all into Vec)
    use contacts::store::CNContactStore;
    use contacts::fetch_request::CNContactFetchRequest;
    use contacts::contact::CNContactKey;

    let store = CNContactStore::new()?;
    let request = CNContactFetchRequest::new([CNContactKey::GivenName, CNContactKey::FamilyName]);
    let contacts = AsyncCNContactStore::enumerate_contacts(&store, &request).await?;
    println!("{} contacts", contacts.len());
    Ok(())
}
```

| Apple API | Rust Future | Notes |
|-----------|-------------|-------|
| `requestAccess(for:completionHandler:)` | `RequestAccessFuture` | `Future<bool>` |
| `enumerateContacts(with:usingBlock:)` | `EnumerateContactsFuture` | Collects all → `Future<Vec<CNContact>>` |

A `Stream`-based Tier-2 wrapper for incremental enumeration will follow in a
future release.

## Highlights

- `CNContactStore` authorization, fetch, save, container, group, history-token, `CNEntityType`, and `CNContactsUserDefaults` helpers
- Expanded `CNContact` / `CNMutableContact` coverage for names, phonetics, notes, image data, dates, relations, social profiles, instant-message addresses, raw field constants, and `NSItemProvider` round-tripping
- `CNMutableGroup`, `CNMutablePostalAddress`, subgroup/member save operations, and group/container predicate factories
- `CNContactFetchRequest`, `CNChangeHistoryFetchRequest`, `CNFetchRequest`, and `CNKeyDescriptor` builders for comparator, formatter, vCard, change-history, and raw `NSString` key descriptors
- `CNContactFormatter` and `CNPostalAddressFormatter` string / attributed-string helpers
- `CNChangeHistoryFetchRequest`, `CNChangeHistoryEventVisitor`, `CNFetchResult`, and `CNContactStoreDidChangeNotification` support
- Exhaustive typed wrappers for Contacts keys, labels, services, relation labels, `CNErrorCode`, `CNErrorDomain`, and `CNErrorUserInfo*`
- `CNContactVCardSerialization` round-tripping between `CNContact` values and vCard bytes

## Examples

The crate ships thirteen numbered examples, one per logical area, including:

- `01_contacts_store_smoke`
- `07_format_and_print`
- `08_change_notifications`
- `11_vcard_serialization`
- `13_user_defaults`

Run them all with:

```bash
for ex in examples/*.rs; do
  cargo run --example "$(basename "$ex" .rs)"
done
```

## Tests and verification

```bash
cargo clippy --all-targets -- -D warnings
cargo test
```

## Authorization

`Contacts.framework` access is gated by the user's privacy settings, and `request_access` is the only call in this crate that can show the permission prompt. Left alone, Contacts asks on the first store access and blocks the calling thread until someone answers, which never happens on a headless machine. So every `CNContactStore` call that reads or saves (enumerating and fetching contacts, sync or async, groups, containers, the default container, the history token, change history and save requests) first checks `CNContactStore::authorization_status()`. Unless access is authorized, it returns `ContactsError::NotAuthorized(status)` without touching the store. Call `request_access` while the status is `NotDetermined`.

The store, group and container examples therefore never force a permission prompt; they report current availability and keep running in restricted environments.

An app bundle needs an `NSContactsUsageDescription` entry in its `Info.plist` before the system shows the permission prompt, and reading or writing `CNContactKey::Note` requires the `com.apple.developer.contacts.notes` entitlement.

`CNContactStore::request_access(timeout)` blocks until the user answers the permission prompt, or for at most `timeout` when it is `Some`. If the timeout expires first it returns `ContactsError::TimedOut` rather than a denial, and the prompt stays on screen; call it again once the user has answered. `AsyncCNContactStore::request_access` waits for the answer without blocking a thread. Errors from the async API carry the framework's `NSError` domain and code in `ContactsError::Framework`, as the blocking API does.

## Fetching and updating contacts

A `CNContact` only holds the keys it was fetched with, listed in `fetched_keys`; keys that Contacts did not fetch are never read, so descriptor-based fetches (formatter, comparator, vCard) no longer risk `CNPropertyNotFetchedException`. `CNMutableContact::from(contact)` marks only the fetched fields as present. Updating a contact writes exactly the fields that are `Some` (or whose `clear_*` flag is set) and leaves every other field untouched, so converting a partially fetched contact and saving it cannot erase phone numbers, addresses or other lists that were not fetched.

The `Debug` output of `CNContact` and `CNMutableContact` redacts names, organization details, notes, phone numbers, emails, addresses and other personal fields, and image bytes, showing only whether a value is present or how many entries a list holds.

## Coverage audit

See [COVERAGE.md](COVERAGE.md) for the per-area implementation matrix and [COVERAGE_AUDIT.md](COVERAGE_AUDIT.md) for the top-level declaration audit. The audit counts declarations that have a dedicated Rust type or helper; it does not measure whether each bridged call behaves correctly.

## License

Licensed under either of [Apache-2.0](LICENSE-APACHE) or [MIT](LICENSE-MIT) at your option.
