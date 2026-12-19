// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use live_environment::parse_cmdline;

#[test]
fn parse_cmdline_handles_flags_and_key_values() {
    // Arrange
    let cmdline = "BOOT_IMAGE=/live/vmlinuz boot=live quiet splash persistence";

    // Act
    let map = parse_cmdline(cmdline);

    // Assert
    assert_eq!(map.get("boot").map(String::as_str), Some("live"));
    assert_eq!(map.get("persistence").map(String::as_str), Some("1"));
}
