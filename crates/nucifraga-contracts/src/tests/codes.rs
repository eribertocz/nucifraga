use crate::form::{ErrorCode, Form};
use crate::{Code, Word};

/// Those of the errors that there are, with their class.
const CODES: [(&str, &str); 19] = [
    ("NUC_API_INTERNAL", "internal"),
    ("NUC_API_ROUTE", "not_found"),
    ("NUC_AUD_BROKEN", "internal"),
    ("NUC_AUD_CANNOT_RECORD", "unavailable"),
    ("NUC_AUD_NO_OUTSIDE_COPY", "unavailable"),
    ("NUC_DEL_COMMAND", "invalid"),
    ("NUC_DEL_COMMAND_LATER", "invalid"),
    ("NUC_DEL_CONFIGURATION", "invalid"),
    ("NUC_DEL_LISTEN", "unavailable"),
    ("NUC_DEL_NOT_ANSWERING", "unavailable"),
    ("NUC_DEL_STATE_NEWER", "conflict"),
    ("NUC_LIM_TOO_LARGE", "invalid"),
    ("NUC_STO_DAMAGED", "internal"),
    ("NUC_STO_KEY", "invalid"),
    ("NUC_STO_LOCKED", "conflict"),
    ("NUC_STO_NOTHING_KEPT", "conflict"),
    ("NUC_STO_NOT_CONDITIONAL", "invalid"),
    ("NUC_STO_NOT_EMPTY", "conflict"),
    ("NUC_STO_UNAVAILABLE", "unavailable"),
];

#[test]
fn eng_1_4_every_code_has_its_text_and_its_class() {
    let codes = Code::ALL
        .iter()
        .map(|code| (code.word(), code.class().word()));
    assert!(codes.eq(CODES));
    for code in Code::ALL {
        assert!(ErrorCode::admits(code.text().as_str()) && code.text().as_str() == code.word());
    }
}
