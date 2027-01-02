//! Binary values as they are written: base64url, without filling and without bits left over (FMT-1.4).

const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

pub(crate) fn write(bytes: &[u8]) -> String {
    let mut text = String::new();
    for three in bytes.chunks(3) {
        let bits = three.iter().enumerate().fold(0_u32, |bits, (at, byte)| {
            let place = [16_u32, 8, 0].get(at).copied().unwrap_or_default();
            bits | (u32::from(*byte) << place)
        });
        let places = [18_u32, 12, 6, 0];
        for place in places.iter().take(three.len().saturating_add(1)) {
            let digit = usize::try_from((bits >> place) & 63).unwrap_or_default();
            text.extend(DIGITS.get(digit).map(|digit| char::from(*digit)));
        }
    }
    text
}

/// The bytes of a text, if it is exactly how they are written.
pub(crate) fn read(text: &str) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    for four in text.as_bytes().chunks(4) {
        let mut bits = 0_u32;
        for (character, place) in four.iter().zip([18_u32, 12, 6, 0]) {
            let digit = DIGITS.iter().position(|digit| digit == character)?;
            bits |= u32::try_from(digit).ok()? << place;
        }
        let [_, first, second, third] = bits.to_be_bytes();
        bytes.extend(
            [first, second, third]
                .iter()
                .take(four.len().checked_sub(1)?),
        );
    }
    (write(&bytes) == text).then_some(bytes)
}
