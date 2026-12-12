// netsh int udp show global parsing (tweaks.rs)
// @use src/tweaks.rs parse_uro
#[test] fn uro_rows() {
    let en = "\nUDP Global Parameters\n----------------------------------------------\nReceive Offload State               : enabled\nSend Offload State                  : enabled\n";
    assert_eq!(parse_uro(en), Some(true));
    let off = "UDP Global Parameters\n---\nReceive Offload State : disabled\nSend Offload State : enabled\n";
    assert_eq!(parse_uro(off), Some(false));
    let de = "Globale UDP-Parameter\n---\nEmpfangsoffloadstatus : deaktiviert\nSendeoffloadstatus : aktiviert\n";
    assert_eq!(parse_uro(de), Some(false));
    assert_eq!(parse_uro("The following command was not found: int udp show global."), None);
}
