use super::{is_valid_cycle, smallest_cycle, part_1};

#[test]
fn full_sample() {
    let sample = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    assert_eq!(part_1(sample), 16);
}

#[test]
fn single_color_one() {
    assert_eq!(smallest_cycle("b"), 1);
}

#[test]
fn barcode_full_length() {
    assert_eq!(smallest_cycle("rgb"), 3);
}

#[test]
fn barcode_wildcard() {
    assert_eq!(smallest_cycle("?"), 1);
}

#[test]
fn barcode_pt_1_cycles() {
    assert_eq!(smallest_cycle("rgbrgbrgbr"), 3);
    assert_eq!(smallest_cycle("?rv"), 2);
    assert_eq!(smallest_cycle("o??v???y"), 5);
    assert_eq!(smallest_cycle("??bg?v??"), 4);
    assert_eq!(smallest_cycle("??b?????"), 1);
    assert_eq!(smallest_cycle("???"), 1);
}

#[test]
fn wildcard_slot_assignment_in_place() {
    assert!(is_valid_cycle(b"r?r", 1));
    assert!(!is_valid_cycle(b"r?b", 1));
}
