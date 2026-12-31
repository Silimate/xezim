//! §7.4.1, §7.4.6: a function or method that stores an element of a packed
//! array (`a[i] = v;`) writes that element, also when it runs as bytecode.
//! Its compiler had no table of declared ranges, so the store became one of a
//! single bit from the call on at which the subroutine was compiled. The design
//! compares each form with a model in unpacked arrays. The values are those of
//! Verilator 5.046, which differs only for an index with x bits or outside the
//! range: §7.4.6 lets such a store write nothing.

use super::check_output::check;

#[test]
fn stores_to_packed_elements_in_subroutines() {
    check(
        include_str!("packed_element_stores_in_subroutines.sv"),
        &[
            "last 486d9223 23926d48 486d9223 486d9223",
            "PACKED_ELEMENT_STORES_DONE",
        ],
    );
}
