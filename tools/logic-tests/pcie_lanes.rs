// PCIe link of the graphics card (checks.rs)
// @use src/checks.rs Lane
// @use src/checks.rs pcie_from_lanes
#[cfg(test)]
mod lane_tests {
    use super::*;
    fn l(n: &str, i: u32, v: &str, c: u32, m: u32) -> (String, u32, String, Option<u32>, Option<u32>) {
        (n.into(), i, v.into(), Some(c), Some(m))
    }
    #[test]
    fn amd_internal_switch_uses_upstream_port() {
        // GPU reports internal x16, upstream port is the real slot link (x8 of x16), AMD CPU root port ignored
        let v = vec![l("RX", 0, "1002", 16, 16), l("RX", 1, "1002", 16, 16), l("RX", 2, "1002", 8, 16), l("RX", 3, "1022", 8, 16)];
        assert_eq!(pcie_from_lanes(&v), Some(("RX".into(), 8, 16)));
    }
    #[test]
    fn x8_card_in_x16_slot_is_fine() {
        let v = vec![l("RX 7600 XT", 0, "1002", 16, 16), l("RX 7600 XT", 1, "1002", 16, 16), l("RX 7600 XT", 2, "1002", 8, 8), l("RX 7600 XT", 3, "1022", 8, 16)];
        assert_eq!(pcie_from_lanes(&v), Some(("RX 7600 XT".into(), 8, 8)));
    }
    #[test]
    fn nvidia_direct() {
        let v = vec![l("RTX", 0, "10DE", 16, 16), l("RTX", 1, "1022", 16, 16)];
        assert_eq!(pcie_from_lanes(&v), Some(("RTX".into(), 16, 16)));
    }
}
