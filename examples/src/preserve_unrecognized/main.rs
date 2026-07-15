use pb_jelly::Message;
use proto_preserve_unrecognized::basic::{
    PersonV1,
    PersonV2,
};

fn main() {
    // A newer service knows about the `email` field.
    let person_v2 = PersonV2 {
        id: 1,
        name: "Parker".to_owned(),
        email: "parker@example.com".to_owned(),
        _unrecognized: vec![],
    };
    let serialized = person_v2.serialize_to_vec();

    // An older service, still running the `PersonV1` schema, doesn't know about `email`.
    // Without `(rust.preserve_unrecognized)`, deserializing here would silently drop the
    // `email` field, and it would be lost forever if this service re-serialized the message.
    let person_v1 = PersonV1::deserialize_from_slice(&serialized).expect("failed to deserialize");

    assert_eq!(person_v1.id, 1);
    assert_eq!(person_v1.name, "Parker");
    // `email` isn't a field on `PersonV1`, but its bytes are preserved here.
    assert!(!person_v1._unrecognized.is_empty());

    // Now imagine this old service just forwards the message along, e.g. through a proxy or
    // into a datastore, by re-serializing it.
    let forwarded = person_v1.serialize_to_vec();

    // Once it reaches a service running the newer `PersonV2` schema, `email` is right where we
    // left it, even though the intermediate `PersonV1` service never understood it.
    let roundtripped = PersonV2::deserialize_from_slice(&forwarded).expect("failed to deserialize");

    assert_eq!(roundtripped, person_v2);
    println!("Successfully round-tripped: {roundtripped:#?}");
}
