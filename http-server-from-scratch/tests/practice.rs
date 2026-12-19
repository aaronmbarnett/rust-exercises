// A small example of testing I/O entirely in memory. Add your own tests here
// or in a #[cfg(test)] module next to the function you want to test.
use std::io::{Cursor, Read};

#[test]
fn a_read_can_leave_part_of_the_buffer_untouched() {
    let mut source = Cursor::new(b"hi");
    let mut buffer = [b'_'; 5];
    let count = source.read(&mut buffer).unwrap();
    assert_eq!(&buffer[..count], b"hi");
    assert_eq!(&buffer[count..], b"___");
}
