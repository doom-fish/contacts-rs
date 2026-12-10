import Contacts
import Foundation

enum CNRContactKey: String, Codable, Hashable {
  case identifier
  case contactType
  case namePrefix
  case givenName
  case middleName
  case familyName
  case previousFamilyName
  case nameSuffix
  case nickname
  case organizationName
  case departmentName
  case jobTitle
  case phoneticGivenName
  case phoneticMiddleName
  case phoneticFamilyName
  case phoneticOrganizationName
  case note
  case imageData
  case thumbnailImageData
  case imageDataAvailable
  case phoneNumbers
  case emailAddresses
  case postalAddresses
  case dates
  case urlAddresses
  case contactRelations
  case socialProfiles
  case instantMessageAddresses
  case birthday
  case nonGregorianBirthday
}

enum CNRContactSortOrder: String, Codable {
  case none
  case userDefault
  case givenName
  case familyName
}

enum CNRContactType: String, Codable {
  case person
  case organization
}

struct CNRContactPayload: Codable {
  var identifier: String
  var fetchedKeys: [CNRContactKey]
  var contactType: CNRContactType?
  var namePrefix: String?
  var givenName: String?
  var middleName: String?
  var familyName: String?
  var previousFamilyName: String?
  var nameSuffix: String?
  var nickname: String?
  var organizationName: String?
  var departmentName: String?
  var jobTitle: String?
  var phoneticGivenName: String?
  var phoneticMiddleName: String?
  var phoneticFamilyName: String?
  var phoneticOrganizationName: String?
  var note: String?
  var imageData: Data?
  var thumbnailImageData: Data?
  var imageDataAvailable: Bool?
  var phoneNumbers: [CNRLabeledValuePayload<CNRPhoneNumberPayload>]
  var emailAddresses: [CNRLabeledValuePayload<String>]
  var postalAddresses: [CNRLabeledValuePayload<CNRPostalAddressPayload>]
  var dates: [CNRLabeledValuePayload<CNRDateComponentsPayload>]
  var urlAddresses: [CNRLabeledValuePayload<String>]
  var contactRelations: [CNRLabeledValuePayload<CNRContactRelationPayload>]
  var socialProfiles: [CNRLabeledValuePayload<CNRSocialProfilePayload>]
  var instantMessageAddresses: [CNRLabeledValuePayload<CNRInstantMessageAddressPayload>]
  var birthday: CNRDateComponentsPayload?
  var nonGregorianBirthday: CNRDateComponentsPayload?
}

func cnrPayloadContactType(from contactType: CNContactType) -> CNRContactType {
  switch contactType {
  case .person:
    .person
  case .organization:
    .organization
  @unknown default:
    .person
  }
}

func cnrNativeContactType(_ contactType: CNRContactType) -> CNContactType {
  switch contactType {
  case .person:
    .person
  case .organization:
    .organization
  }
}

func cnrContactKeyConstant(_ key: CNRContactKey) -> NSString {
  switch key {
  case .identifier:
    CNContactIdentifierKey as NSString
  case .contactType:
    CNContactTypeKey as NSString
  case .namePrefix:
    CNContactNamePrefixKey as NSString
  case .givenName:
    CNContactGivenNameKey as NSString
  case .middleName:
    CNContactMiddleNameKey as NSString
  case .familyName:
    CNContactFamilyNameKey as NSString
  case .previousFamilyName:
    CNContactPreviousFamilyNameKey as NSString
  case .nameSuffix:
    CNContactNameSuffixKey as NSString
  case .nickname:
    CNContactNicknameKey as NSString
  case .organizationName:
    CNContactOrganizationNameKey as NSString
  case .departmentName:
    CNContactDepartmentNameKey as NSString
  case .jobTitle:
    CNContactJobTitleKey as NSString
  case .phoneticGivenName:
    CNContactPhoneticGivenNameKey as NSString
  case .phoneticMiddleName:
    CNContactPhoneticMiddleNameKey as NSString
  case .phoneticFamilyName:
    CNContactPhoneticFamilyNameKey as NSString
  case .phoneticOrganizationName:
    CNContactPhoneticOrganizationNameKey as NSString
  case .note:
    CNContactNoteKey as NSString
  case .imageData:
    CNContactImageDataKey as NSString
  case .thumbnailImageData:
    CNContactThumbnailImageDataKey as NSString
  case .imageDataAvailable:
    CNContactImageDataAvailableKey as NSString
  case .phoneNumbers:
    CNContactPhoneNumbersKey as NSString
  case .emailAddresses:
    CNContactEmailAddressesKey as NSString
  case .postalAddresses:
    CNContactPostalAddressesKey as NSString
  case .dates:
    CNContactDatesKey as NSString
  case .urlAddresses:
    CNContactUrlAddressesKey as NSString
  case .contactRelations:
    CNContactRelationsKey as NSString
  case .socialProfiles:
    CNContactSocialProfilesKey as NSString
  case .instantMessageAddresses:
    CNContactInstantMessageAddressesKey as NSString
  case .birthday:
    CNContactBirthdayKey as NSString
  case .nonGregorianBirthday:
    CNContactNonGregorianBirthdayKey as NSString
  }
}

func cnrEncodeContact(
  _ contact: CNContact,
  requestedKeys: Set<CNRContactKey>
) -> CNRContactPayload {
  let keys = requestedKeys.union([.identifier]).filter {
    contact.isKeyAvailable(cnrContactKeyConstant($0) as String)
  }
  func read<T>(_ key: CNRContactKey, _ value: () -> T) -> T? {
    keys.contains(key) ? value() : nil
  }
  func readList<T>(_ key: CNRContactKey, _ value: () -> [T]) -> [T] {
    keys.contains(key) ? value() : []
  }
  return CNRContactPayload(
    identifier: contact.identifier,
    fetchedKeys: keys.sorted { $0.rawValue < $1.rawValue },
    contactType: read(.contactType) { cnrPayloadContactType(from: contact.contactType) },
    namePrefix: read(.namePrefix) { contact.namePrefix },
    givenName: read(.givenName) { contact.givenName },
    middleName: read(.middleName) { contact.middleName },
    familyName: read(.familyName) { contact.familyName },
    previousFamilyName: read(.previousFamilyName) { contact.previousFamilyName },
    nameSuffix: read(.nameSuffix) { contact.nameSuffix },
    nickname: read(.nickname) { contact.nickname },
    organizationName: read(.organizationName) { contact.organizationName },
    departmentName: read(.departmentName) { contact.departmentName },
    jobTitle: read(.jobTitle) { contact.jobTitle },
    phoneticGivenName: read(.phoneticGivenName) { contact.phoneticGivenName },
    phoneticMiddleName: read(.phoneticMiddleName) { contact.phoneticMiddleName },
    phoneticFamilyName: read(.phoneticFamilyName) { contact.phoneticFamilyName },
    phoneticOrganizationName: read(.phoneticOrganizationName) { contact.phoneticOrganizationName },
    note: read(.note) { contact.note },
    imageData: read(.imageData) { contact.imageData } ?? nil,
    thumbnailImageData: read(.thumbnailImageData) { contact.thumbnailImageData } ?? nil,
    imageDataAvailable: read(.imageDataAvailable) { contact.imageDataAvailable },
    phoneNumbers: readList(.phoneNumbers) {
      contact.phoneNumbers.map {
        CNRLabeledValuePayload(
          identifier: $0.identifier, label: $0.label, value: cnrEncodePhoneNumber($0.value))
      }
    },
    emailAddresses: readList(.emailAddresses) {
      contact.emailAddresses.map {
        CNRLabeledValuePayload(
          identifier: $0.identifier, label: $0.label, value: $0.value as String)
      }
    },
    postalAddresses: readList(.postalAddresses) {
      contact.postalAddresses.map {
        CNRLabeledValuePayload(
          identifier: $0.identifier, label: $0.label, value: cnrEncodePostalAddress($0.value))
      }
    },
    dates: readList(.dates) {
      contact.dates.compactMap { labeled in
        cnrEncodeDateComponents(labeled.value).map {
          CNRLabeledValuePayload(identifier: labeled.identifier, label: labeled.label, value: $0)
        }
      }
    },
    urlAddresses: readList(.urlAddresses) {
      contact.urlAddresses.map {
        CNRLabeledValuePayload(
          identifier: $0.identifier, label: $0.label, value: $0.value as String)
      }
    },
    contactRelations: readList(.contactRelations) {
      contact.contactRelations.map {
        CNRLabeledValuePayload(
          identifier: $0.identifier, label: $0.label, value: cnrEncodeContactRelation($0.value))
      }
    },
    socialProfiles: readList(.socialProfiles) {
      contact.socialProfiles.map {
        CNRLabeledValuePayload(
          identifier: $0.identifier, label: $0.label, value: cnrEncodeSocialProfile($0.value))
      }
    },
    instantMessageAddresses: readList(.instantMessageAddresses) {
      contact.instantMessageAddresses.map {
        CNRLabeledValuePayload(
          identifier: $0.identifier, label: $0.label,
          value: cnrEncodeInstantMessageAddress($0.value))
      }
    },
    birthday: read(.birthday) { cnrEncodeDateComponents(contact.birthday) } ?? nil,
    nonGregorianBirthday: read(.nonGregorianBirthday) {
      cnrEncodeDateComponents(contact.nonGregorianBirthday)
    } ?? nil
  )
}

@_cdecl("cn_contact_localized_string_for_key")
public func cn_contact_localized_string_for_key(
  _ keyJSON: UnsafePointer<CChar>?,
  _ outError: UnsafeMutablePointer<UnsafeMutablePointer<CChar>?>?
) -> UnsafeMutablePointer<CChar>? {
  do {
    let key = try cnrDecodeJSON(keyJSON, as: CNRContactKey.self)
    return cnrCString(CNContact.localizedString(forKey: cnrContactKeyConstant(key) as String))
  } catch {
    cnrSetError(outError, error)
    return nil
  }
}

func cnrAvailableContactKeys(_ contact: CNContact) -> Set<CNRContactKey> {
  Set(cnrAllContactKeys().filter { contact.isKeyAvailable(cnrContactKeyConstant($0) as String) })
}

@_cdecl("cn_contact_item_provider_readable_type_identifiers_json")
public func cn_contact_item_provider_readable_type_identifiers_json(
  _ outError: UnsafeMutablePointer<UnsafeMutablePointer<CChar>?>?
) -> UnsafeMutablePointer<CChar>? {
  do {
    return cnrCString(try cnrEncodeJSON(CNContact.readableTypeIdentifiersForItemProvider))
  } catch {
    cnrSetError(outError, error)
    return nil
  }
}

@_cdecl("cn_contact_item_provider_writable_type_identifiers_json")
public func cn_contact_item_provider_writable_type_identifiers_json(
  _ contactJSON: UnsafePointer<CChar>?,
  _ outError: UnsafeMutablePointer<UnsafeMutablePointer<CChar>?>?
) -> UnsafeMutablePointer<CChar>? {
  do {
    let contact = try cnrDecodeJSON(contactJSON, as: CNRContactPayload.self)
    return cnrCString(try cnrEncodeJSON(cnrMutableContact(from: contact).writableTypeIdentifiersForItemProvider))
  } catch {
    cnrSetError(outError, error)
    return nil
  }
}

@_cdecl("cn_contact_item_provider_data_from_contact_json")
public func cn_contact_item_provider_data_from_contact_json(
  _ contactJSON: UnsafePointer<CChar>?,
  _ typeIdentifier: UnsafePointer<CChar>?,
  _ outError: UnsafeMutablePointer<UnsafeMutablePointer<CChar>?>?
) -> UnsafeMutablePointer<CChar>? {
  guard let typeIdentifier else {
    cnrSetMessageError(outError, message: "missing NSItemProvider type identifier")
    return nil
  }

  do {
    let contact = try cnrDecodeJSON(contactJSON, as: CNRContactPayload.self)
    let nativeContact = cnrMutableContact(from: contact)
    final class LoadDataOutcome: @unchecked Sendable {
      let lock = NSLock()
      var encodedData: String?
      var capturedError: Error?
    }
    let semaphore = DispatchSemaphore(value: 0)
    let outcome = LoadDataOutcome()

    _ = nativeContact.loadData(
      withTypeIdentifier: String(cString: typeIdentifier),
      forItemProviderCompletionHandler: { data, error in
        let encoded = data?.base64EncodedString()
        outcome.lock.lock()
        outcome.encodedData = encoded
        outcome.capturedError = error
        outcome.lock.unlock()
        semaphore.signal()
      })

    if semaphore.wait(timeout: .now() + .seconds(30)) == .timedOut {
      throw NSError(
        domain: "contacts-rs",
        code: -1,
        userInfo: [NSLocalizedDescriptionKey: "CNContact.loadData(withTypeIdentifier:) timed out"]
      )
    }

    outcome.lock.lock()
    let encodedData = outcome.encodedData
    let capturedError = outcome.capturedError
    outcome.lock.unlock()
    if let capturedError {
      throw capturedError
    }
    guard let encodedData else {
      throw NSError(
        domain: "contacts-rs",
        code: -1,
        userInfo: [NSLocalizedDescriptionKey: "CNContact.loadData(withTypeIdentifier:) returned no data"]
      )
    }

    return cnrCString(encodedData)
  } catch {
    cnrSetError(outError, error)
    return nil
  }
}

@_cdecl("cn_contact_from_item_provider_data_base64")
public func cn_contact_from_item_provider_data_base64(
  _ base64Data: UnsafePointer<CChar>?,
  _ typeIdentifier: UnsafePointer<CChar>?,
  _ outError: UnsafeMutablePointer<UnsafeMutablePointer<CChar>?>?
) -> UnsafeMutablePointer<CChar>? {
  guard let base64Data else {
    cnrSetMessageError(outError, message: "missing item-provider data")
    return nil
  }
  guard let typeIdentifier else {
    cnrSetMessageError(outError, message: "missing NSItemProvider type identifier")
    return nil
  }

  do {
    guard let data = Data(base64Encoded: String(cString: base64Data)) else {
      throw NSError(
        domain: "contacts-rs",
        code: -1,
        userInfo: [NSLocalizedDescriptionKey: "invalid base64 item-provider payload"]
      )
    }
    let contact = try CNContact.object(
      withItemProviderData: data,
      typeIdentifier: String(cString: typeIdentifier))
    let requestedKeys = cnrAvailableContactKeys(contact)
    return cnrCString(try cnrEncodeJSON(cnrEncodeContact(contact, requestedKeys: requestedKeys)))
  } catch {
    cnrSetError(outError, error)
    return nil
  }
}
