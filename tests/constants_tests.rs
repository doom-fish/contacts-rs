use contacts::prelude::*;

#[test]
fn constant_families_resolve_native_values() {
    for key in CNContactKey::all_supported() {
        assert_ne!(key.value().unwrap(), "");
    }

    for &key in CNContainerKey::all_supported() {
        assert_ne!(key.value().unwrap(), "");
    }
    for &key in CNGroupKey::all_supported() {
        assert_ne!(key.value().unwrap(), "");
    }
    for &key in CNPostalAddressKey::all_supported() {
        assert_ne!(key.value().unwrap(), "");
    }
    for &key in CNInstantMessageAddressKey::all_supported() {
        assert_ne!(key.value().unwrap(), "");
    }
    for &key in CNSocialProfileKey::all_supported() {
        assert_ne!(key.value().unwrap(), "");
    }

    for &label in CNLabeledValueLabel::all_supported() {
        assert_ne!(label.value().unwrap(), "");
    }
    for &label in CNEmailAddressLabel::all_supported() {
        assert_ne!(label.value().unwrap(), "");
    }
    for &label in CNUrlAddressLabel::all_supported() {
        assert_ne!(label.value().unwrap(), "");
    }
    for &label in CNDateLabel::all_supported() {
        assert_ne!(label.value().unwrap(), "");
    }
    for &label in CNPhoneNumberLabel::all_supported() {
        assert_ne!(label.value().unwrap(), "");
    }
    for &label in CNContactRelationLabel::all_supported() {
        assert_ne!(label.value().unwrap(), "");
    }

    for &service in CNInstantMessageService::all_supported() {
        assert_ne!(service.value().unwrap(), "");
    }
    for &service in CNSocialProfileService::all_supported() {
        assert_ne!(service.value().unwrap(), "");
    }
    for &key in CNErrorUserInfoKey::all_supported() {
        assert_ne!(key.value().unwrap(), "");
    }

    assert_ne!(contact_property_not_fetched_exception_name().unwrap(), "");
    assert_ne!(contacts_error_domain().unwrap(), "");

    assert_ne!(CNContactKey::GivenName.localized_string().unwrap(), "");
    assert_ne!(CNPostalAddressKey::Street.localized_string().unwrap(), "");
    assert_ne!(
        CNInstantMessageAddressKey::Username
            .localized_string()
            .unwrap(),
        ""
    );
    assert_ne!(CNSocialProfileKey::Username.localized_string().unwrap(), "");
    assert_ne!(CNLabeledValueLabel::Home.localized_string().unwrap(), "");
    assert_ne!(
        CNContactRelationLabel::Friend.localized_string().unwrap(),
        ""
    );
    assert_ne!(
        CNInstantMessageService::Skype.localized_string().unwrap(),
        ""
    );
    assert_ne!(
        CNSocialProfileService::Twitter.localized_string().unwrap(),
        ""
    );
}

#[test]
fn mutable_postal_address_roundtrips() {
    let mutable = CNMutablePostalAddress::new()
        .with_street("1 Infinite Loop")
        .with_city("Cupertino")
        .with_state("CA")
        .with_postal_code("95014")
        .with_country("USA")
        .with_iso_country_code("US");

    let immutable: CNPostalAddress = mutable.clone().into();
    let roundtrip: CNMutablePostalAddress = immutable.into();

    assert_eq!(roundtrip, mutable);
}
