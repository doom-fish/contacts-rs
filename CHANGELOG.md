# Changelog

All notable changes to `contacts` are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.5.0] - 2026-12-10

### Changed

- Require doom-fish-utils 0.5.

### Fixed

- Synchronize `CNContact.loadData` completion outputs with an `NSLock`-guarded box.

## [0.4.3] - 2026-12-02

### Fixed

- A binary in another package that uses this crate now starts on Apple silicon with the default deployment target. Before, it stopped at launch with `Library not loaded: @rpath/libswift_Concurrency.dylib`, because the rpaths of the build script apply only to the targets of this package. The Swift bridge now calls `CNContactStore.requestAccess(for:completionHandler:)` and runs contact enumeration on a dispatch queue. It no longer uses the Swift concurrency library ([doom-fish/screencapturekit-rs#171](https://github.com/doom-fish/screencapturekit-rs/issues/171)).
- The build script no longer adds the `usr/lib/swift/macosx` directory of the Xcode toolchain as an rpath. That directory does not contain the Swift runtime libraries ([doom-fish/screencapturekit-rs#171](https://github.com/doom-fish/screencapturekit-rs/issues/171)).
- The README tells how to build an `x86_64` binary for macOS 13.0. With the default `x86_64` target, macOS 10.12, the binary loads the Swift runtime through `@rpath` and stops at launch ([doom-fish/screencapturekit-rs#171](https://github.com/doom-fish/screencapturekit-rs/issues/171)).

## [0.4.2] - 2026-10-26

### Fixed

- Update the test assertions for Clippy 1.99 on hosted runners.

## [0.4.1] - 2026-10-26

### Fixed

- Build the Swift bridge with the default SwiftPM build engine and use its reported product directory.

## [0.4.0] - 2026-09-24

### Security

- `Debug` for `CNContact` and `CNMutableContact` no longer prints names,
  organization details, notes, phone numbers, emails, addresses or image
  bytes; it shows only whether each field is present or how many entries a
  list holds. Types that embed contacts (save requests, change-history
  events, fetch results) inherit the redaction.
- JSON parse errors no longer include the raw payload, which is contact data.

### Fixed

- Store calls no longer hang while Contacts access is undecided. Contacts
  asks for access implicitly on the first store call and blocks the calling
  thread until the user answers, so on a headless machine
  `enumerate_contacts` (sync and async), fetches, group and container reads,
  the history token, change history and saves waited forever. They now check
  `authorization_status()` first and return `ContactsError::NotAuthorized`
  without calling into the store.
- `update_contact(CNMutableContact::from(contact))` no longer erases data.
  The conversion used to mark every list field as present even when it was
  not fetched, and the update re-fetched every key, so a default-key fetch
  followed by an update wiped phone numbers, emails, addresses, dates, URLs,
  relations, social profiles and instant-message addresses. The conversion
  now marks only fetched keys, and an update fetches and writes exactly the
  fields that are `Some` or have a `clear_*` flag set. Deletes fetch only the
  identifier.
- Fetches no longer abort with `CNPropertyNotFetchedException`. The encoder
  read every key a hard-coded descriptor list claimed, but the vCard
  descriptor does not fetch `note` or `imageDataAvailable` and the formatter
  descriptor does not fetch `previousFamilyName`. Every read is now guarded
  by `isKeyAvailable`, and `fetched_keys` lists what Contacts fetched.
- Fetch requests using `CNContactVCardSerialization::descriptor_for_required_keys()`
  failed to decode in the bridge (`vCardRequiredKeys` versus
  `vcardRequiredKeys`); they now work.
- The method-pointer casts for `unifiedMeContactWithKeysToFetch:error:` and
  `enumeratorForChangeHistoryFetchRequest:error:` use
  `AutoreleasingUnsafeMutablePointer<NSError?>`, so the "no Me card" path no
  longer over-releases the autoreleased `NSError`.
- `CNContactStore::request_access` returns `ContactsError::TimedOut` when the
  permission prompt is still unanswered at the caller's timeout instead of
  `Ok(false)`, and the late completion no longer races with the caller.
- Async errors carry the `NSError` domain and code as
  `ContactsError::Framework` instead of a bare message string.
- `as!` casts in the bridge became errors, and the fallback error payload is
  a constant JSON document.

### Changed

- **Breaking:** `CNMutableContact::from(CNContact)` leaves fields `None` when
  their key was not fetched, and `update_contact` writes only the fields that
  are set.
- **Breaking:** `CNContactStore::request_access` and
  `request_access_for_entity_type` take `timeout: Option<Duration>` instead
  of waiting a fixed 30 seconds; `None` waits until the user answers.
- **Breaking:** every `CNContactStore` call that reads or saves, and
  `AsyncCNContactStore::enumerate_contacts` and `enumerate_contacts_limited`,
  return `ContactsError::NotAuthorized(status)` unless the authorization
  status is `Authorized` or `Limited`, instead of raising the permission
  prompt. `request_access` is the only call that prompts.
- **Breaking:** `CNContactStore::default_container_identifier` returns
  `Result<Option<String>, ContactsError>` instead of `Option<String>`.
- **Breaking:** `ContactsError` gained `TimedOut` and `NotAuthorized`
  variants (the enum was already `#[non_exhaustive]`), and async framework
  errors are `ContactsError::Framework` rather than
  `ContactsError::OperationFailed`. An async enumeration request that cannot
  be encoded fails with `ContactsError::InvalidArgument`.
- `CNContact` and `CNMutableContact` implement `Debug` by hand instead of
  deriving it.
- `rust-version` is now 1.82 and `doom-fish-utils` must be `>=0.4.1, <0.5`.

## [0.3.9] - 2026-06-06

- Guarded the Contacts async callbacks and retained the store for the
  duration of the async enumeration task, so a dropped store is no longer
  dereferenced.

## [0.3.8] - 2026-05-20

- Migrated local `take_string` body to call `doom_fish_utils::ffi_string::take_owned_cstring_c`. Centralises the duplicated FFI take-string pattern fleet-wide. No public API change.

## [0.3.7] - 2026-05-20

- Added in-`src/` unit tests across `contact.rs`, `error.rs`, `properties.rs`, and `constants.rs` (Tier 2 quality polish), providing fast `cargo test --lib` fail-fast signal alongside the existing integration tests under `tests/`.

## [0.3.6] - 2026-05-20

- Clippy hygiene sweep: cleared all `-D warnings` lints across the crate. No public API change.

## [0.3.5] - 2026-05-20

- Widen `doom-fish-utils` dependency bound to `<0.4` so the 0.3.x SPSC-ring release resolves cleanly. No source changes.

## [0.3.4] - 2026-05-19

- Bump MSRV from 1.70 to 1.76 to match fleet baseline.

## [0.3.3] - 2026-05-18

- Added concise rustdoc coverage to every public item in non-generated `src/` modules, including re-export module headers and public builder APIs.
- Reached 100.0% rustdoc documentation coverage for non-generated source (`cargo +nightly rustdoc --lib --all-features -- -Z unstable-options --show-coverage`).

## [0.3.2] - 2026-05-18

- Widen doom-fish-utils version bound to `<0.3` so 0.2.x resolves.

## 0.3.1 - 2026-05-17

### Fixed

- Removed broken doc link to `pollster::block_on` in `AsyncCNContactStore` (was causing `cargo doc` warning).

## 0.3.0 - 2026-05-17

### Added — Async API (Tier 1)

New `async` Cargo feature enabling executor-agnostic `Future` wrappers for
`CNContactStore` completion-handler APIs.

| Apple API | Rust type | Notes |
|-----------|-----------|-------|
| `CNContactStore.requestAccess(for:completionHandler:)` | `RequestAccessFuture` | Completion handler → `Future<bool>` |
| `CNContactStore.enumerateContacts(with:usingBlock:)` | `EnumerateContactsFuture` | Collects all matching contacts into `Vec<CNContact>` |

The `async_api` module is gated behind `features = ["async"]`.  A
`Stream`-based Tier-2 wrapper for incremental enumeration will follow in a
future release.

Two new examples:
- `14_async_request_access` — async authorization request
- `15_async_enumerate_contacts` — async contact enumeration with limit

Sync-only APIs (`containers(matching:)`, `fetch_change_history`) have no async
wrapper — they are already instant on the calling thread.

Change notifications (`NotificationCenter`) are deferred to Tier 2 (Stream).

## 0.2.2 - 2026-05-17

- Reached 100% top-level `Contacts.framework` declaration coverage in `COVERAGE_AUDIT.md`.
- Added exhaustive typed wrappers for remaining Contacts constant families, including container/group keys, error-domain and user-info keys, phone/email/URL/date labels, instant-message/social-profile services, and every contact-relation label.
- Added `CNMutablePostalAddress`, `CNEntityType`, `CNChangeHistoryEventVisitor`, and raw `NSString` `CNKeyDescriptor` support.

## 0.2.1 - 2026-05-16

- Added `CNContactsUserDefaults` with safe accessors for the shared defaults sort order and country code.
- Added public `CNFetchRequest` and `CNKeyDescriptor` wrappers plus builder helpers for contact and change-history fetch requests.
- Added `CNContact` `NSItemProvider` helpers for type identifiers and in-memory item-provider round-tripping.
- Added typed `CNErrorCode` mappings, a thirteenth numbered example, and integration coverage for the new APIs.

## 0.2.0 - 2026-05-16

- Split the Swift bridge into logical files for Store, Contact, MutableContact, Group, Container, FetchRequest, FormatAndPrint, ChangeNotifications, Properties, Predicates, VCardSerialization, and ContactRelation.
- Reworked the Rust API into matching modules while keeping a compatibility `types` re-export surface.
- Expanded `CNContact` / `CNMutableContact` coverage to include phonetic names, notes, images, multiple date fields, relations, social profiles, and instant-message addresses.
- Added formatter wrappers, predicate builders, history request types, notification helpers, and vCard round-tripping.
- Added twelve numbered examples plus per-area integration tests.
- Added a framework coverage audit in `COVERAGE.md`.

## 0.1.0 - 2026-05-16

- Initial release.
- Added safe Rust bindings for `CNContactStore`, `CNContact`, `CNMutableContact`, `CNContactFetchRequest`, `CNGroup`, `CNContainer`, and `CNSaveRequest`.
- Added a non-interactive smoke example that reports authorization status and enumerates up to five contacts when already authorized.
