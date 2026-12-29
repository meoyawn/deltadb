// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::network_status::NetworkStatus>::toggle_connectivity_paused
// Address: 0x103a4c33c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCs5yj3heXl1W2_12delta_common14network_statusNtB4_13NetworkStatus26toggle_connectivity_paused(mut a0: *mut (), mut a1: *mut struct_20) -> u32
{
  let mut v1: u32; // w0 | w19
  let mut v2: u32; // w0
  let mut v3: i64; // x22
  
  v3 = *((a0 as i64 + 0x10) as *mut i64);
  v1 = __RNvMs_CserfoXZg3kaN_14network_statusNtB4_19NetworkAvailability22is_connectivity_paused(v3 + 0x10);
  __RNvMs_CserfoXZg3kaN_14network_statusNtB4_19NetworkAvailability23set_connectivity_paused(v3 + 0x10,v1 ^ 1);
  v2 = __RNvMs_CserfoXZg3kaN_14network_statusNtB4_19NetworkAvailability12is_connected(v3 + 0x10);
  if v2 != *((a0 as i64 + 0x30) as *mut u8) {
    *((a0 as i64 + 0x30) as *mut u8) = v2 as u8;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify((*a1).field_0x0,(*a1).field_0x8,(*a1).field_0xc);
  }
  return v1 ^ 1;
}
