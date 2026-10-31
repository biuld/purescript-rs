use super::IntegerLiteral;

#[test]
fn separates_source_values_from_the_signed_runtime_range() {
    for (source, expected) in [
        ("0", Some(0)),
        ("2147483647", Some(i32::MAX)),
        ("+2147483647", Some(i32::MAX)),
        ("-2147483648", Some(i32::MIN)),
        ("0x7fffffff", Some(i32::MAX)),
        ("-0X80000000", Some(i32::MIN)),
        ("2147483648", None),
        ("-2147483649", None),
        ("0x80000000", None),
        ("0xffffffff", None),
        ("-0xffffffff", None),
        ("0x100000000", None),
        ("-0x100000000", None),
        ("9223372036854775808", None),
        ("-9223372036854775809", None),
    ] {
        assert_eq!(IntegerLiteral::parse(source).unwrap().to_i32(), expected);
        if let Some(value) = expected {
            assert_eq!(
                IntegerLiteral::from(value),
                IntegerLiteral::parse(source).unwrap()
            );
        }
    }
    let positive = IntegerLiteral::parse("2147483648").unwrap();
    assert_eq!(positive.to_i32(), None);
    assert_eq!(positive.negated().to_i32(), Some(i32::MIN));
    assert_eq!(positive.negated().negated(), positive);
    assert_eq!(positive.negated().negated().to_i32(), None);
}

#[test]
fn preserves_values_larger_than_host_integers_across_radices_and_signs() {
    for (decimal, hexadecimal) in [
        ("18446744073709551616", "0x10000000000000000"),
        (
            "340282366920938463463374607431768211473",
            "0x100000000000000000000000000000011",
        ),
        (
            "999999999999999999999999999999999999",
            "0xC097CE7BC90715B34B9F0FFFFFFFFF",
        ),
    ] {
        let value = IntegerLiteral::parse(decimal).unwrap();
        assert_eq!(value, IntegerLiteral::parse(hexadecimal).unwrap());
        assert_eq!(value.to_string(), decimal);
        assert_eq!(value.to_i32(), None);
        let negative = value.negated();
        assert_eq!(negative.to_string(), format!("-{decimal}"));
        assert_eq!(
            negative,
            IntegerLiteral::parse(&format!("-{hexadecimal}")).unwrap()
        );
        assert_eq!(negative.to_i32(), None);
        assert_eq!(negative.negated(), value);
    }
}

#[test]
fn canonicalizes_zero_leading_digits_and_spelling_without_losing_magnitude() {
    for source in ["0", "-0", "+0", "00000", "-0x000", "+0X000"] {
        let zero = IntegerLiteral::parse(source).unwrap();
        assert_eq!(zero, IntegerLiteral::parse("0").unwrap());
        assert_eq!(zero.negated(), zero);
        assert_eq!(zero.to_string(), "0");
    }
    assert_eq!(
        IntegerLiteral::parse("+0X00aBcDeF"),
        IntegerLiteral::parse("11259375")
    );
    for value in -2048i32..=2048 {
        let decimal = value.to_string();
        let parsed = IntegerLiteral::parse(&decimal).unwrap();
        assert_eq!(parsed.to_string(), decimal);
        assert_eq!(parsed.to_i32(), Some(value));
        assert_eq!(parsed.negated().to_i32(), Some(-value));
    }
}

#[test]
fn rejects_malformed_literal_syntax_instead_of_manufacturing_a_value() {
    for source in [
        "", "+", "-", "0x", "-0X", "+-1", "--1", "++1", "0x-1", "0x+1", "0xg", "10a", "1_000",
        "1.0", " 1", "1 ", "١", "１", "0xＦ",
    ] {
        assert_eq!(IntegerLiteral::parse(source), None, "{source:?}");
    }
}
