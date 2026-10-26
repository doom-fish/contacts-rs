use contacts::prelude::*;

#[test]
fn localized_property_helpers_return_strings() {
    assert_ne!(
        CNLabeledValue::<String>::localized_string_for_label("home").unwrap(),
        ""
    );
    assert_ne!(
        CNPostalAddress::localized_string_for_key(CNPostalAddressKey::Street).unwrap(),
        ""
    );
    assert_ne!(
        CNSocialProfile::localized_string_for_key(CNSocialProfileKey::Username).unwrap(),
        ""
    );
}
