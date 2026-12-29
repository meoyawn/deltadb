// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread_view::agent_profiles_settings::AgentProfilesSettingsView>::ask_delta_action
// Address: 0x102968700; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCs8IpwkmZUuEM_11thread_view23agent_profiles_settingsNtB2_25AgentProfilesSettingsView16ask_delta_action(mut a0: *mut u64, mut a1: *mut u64, mut a2: u64, mut a3: u64)
{
  let mut v1: i64; // x23
  let mut v2: *mut u64; // x24
  let mut v3: u64; // d0 | q0
  let mut v4: u64; // d1 | q0
  let mut v5: u64; // q1
  
  v1 = a1[0xf];
  if v1 != 0 {
    v2 = a1[0x10] as *mut u64;
    if *v2 as *mut *const () != core::ptr::null_mut__ {
      (*(*v2 as *mut *const ()))(v1);
    }
    if v2[1] != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,v2[1],v2[2]);
    }
  }
  a1[0xf] = a2;
  a1[0x10] = a3;
  v3 = a1[0x15];
  v4 = a1[0x16];
  v5 = a1[0x17];
  a0[0x14] = a1[0x14];
  a0[0x15] = v3;
  a0[0x16] = v4;
  a0[0x17] = v5;
  v3 = a1[9];
  v4 = a1[10];
  v5 = a1[0xb];
  a0[8] = a1[8];
  a0[9] = v3;
  a0[10] = v4;
  a0[0xb] = v5;
  v3 = a1[1];
  v4 = a1[2];
  v5 = a1[3];
  *a0 = *a1;
  a0[1] = v3;
  a0[2] = v4;
  a0[3] = v5;
  v3 = a1[5];
  v4 = a1[6];
  v5 = a1[7];
  a0[4] = a1[4];
  a0[5] = v3;
  a0[6] = v4;
  a0[7] = v5;
  v5 = a1[0x11];
  v3 = a1[0x12];
  v4 = a1[0x13];
  a0[0x10] = a1[0x10];
  a0[0x11] = v5;
  a0[0x12] = v3;
  a0[0x13] = v4;
  v3 = a1[0xd];
  v4 = a1[0xe];
  v5 = a1[0xf];
  a0[0xc] = a1[0xc];
  a0[0xd] = v3;
  a0[0xe] = v4;
  a0[0xf] = v5;
  return;
}
