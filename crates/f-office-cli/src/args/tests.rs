use std::num::NonZeroUsize;

use super::PageRange;

#[test]
fn reads_one_page_or_a_range_of_pages_from_1() {
    let n = |n| NonZeroUsize::new(n).unwrap();
    let one: PageRange = "3".parse().unwrap();
    assert_eq!((one.first(), one.last()), (n(3), n(3)));
    assert_eq!(one.to_string(), "3");
    let range: PageRange = "2-14".parse().unwrap();
    assert_eq!((range.first(), range.last()), (n(2), n(14)));
    assert_eq!(range.to_string(), "2-14");
}

#[test]
fn refuses_a_page_range_that_is_not_one_page_or_a_rising_range() {
    for bad in [
        "",
        "0",
        "03",
        "-2",
        "2-",
        "a",
        "2-1",
        "1-2-3",
        "+1",
        "99999999999999999999999",
    ] {
        let error = bad.parse::<PageRange>().unwrap_err();
        assert!(
            error.to_string().contains("such as 3 or 2-4"),
            "{bad}: {error}"
        );
    }
}
