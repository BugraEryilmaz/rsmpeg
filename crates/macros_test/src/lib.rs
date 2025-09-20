use rsmpeg_macros::IntoStr;
#[derive(Debug, Clone, PartialEq, IntoStr)]
#[into_str_ncc = 4]
pub enum TestEnum {
    #[into_str_label = "first"]
    First(u64, Option<u64>),
    Second,
    #[into_str_label = "value_third"]
    Third{ x: u32 , y: Option<u32> },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_macro() {

        assert_eq!(TestEnum::First(5, Some(10)).into_str(), "first");
        assert_eq!(TestEnum::Second.into_str(), "Second");
        assert_eq!(TestEnum::Third { x: 0, y: None }.into_str(), "value_third");

        assert_eq!(TestEnum::from_str("first"), Some(TestEnum::First(0, None)));
        assert_eq!(TestEnum::from_str("Second"), Some(TestEnum::Second));
        assert_eq!(TestEnum::from_str("value_third"), Some(TestEnum::Third { x: 0, y: None }));
        assert_eq!(TestEnum::from_str("unknown"), None);

        assert_eq!(
            TestEnum::from_str_ignore_case("FIRST"),
            Some(TestEnum::First(0, None))
        );
        assert_eq!(
            TestEnum::from_str_ignore_case("second"),
            Some(TestEnum::Second)
        );
        assert_eq!(
            TestEnum::from_str_ignore_case("VALUE_THIRD"),
            Some(TestEnum::Third { x: 0, y: None })
        );
        assert_eq!(TestEnum::from_str_ignore_case("unknown"), None);

        assert_eq!(TestEnum::from_4cc(b"firs"), Some(TestEnum::First(0, None)));
        assert_eq!(TestEnum::from_4cc(b"seco"), Some(TestEnum::Second));
        assert_eq!(TestEnum::from_4cc(b"valu"), Some(TestEnum::Third { x: 0, y: None }));
    }
}
