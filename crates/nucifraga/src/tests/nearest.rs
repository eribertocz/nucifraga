use crate::nearest::nearest;

#[test]
fn txt_1_5_the_nearest_one_is_the_most_alike_by_letters() {
    let names = ["storage.path", "storage.key", "server.address"];
    assert_eq!(nearest("storge.path", names), Some("storage.path"));
    assert_eq!(nearest("storage.kye", names), Some("storage.key"));
    assert_eq!(nearest("", names), None);
    assert_eq!(nearest("network.proxy", names), None);
    assert_eq!(nearest("año", ["ano"]), Some("ano"));
    assert_eq!(nearest("ab", ["ax", "bb"]), None);
    assert_eq!(nearest("abc", ["abd", "abe"]), Some("abd"));
    assert_eq!(nearest(&"storage.path".repeat(1_000), names), None);
}
