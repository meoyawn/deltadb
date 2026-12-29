// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::mcp_settings::McpSettingsPage>::new
// Address: 0x100abb23c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCs8hsSsqM5tuH_9delta_app12mcp_settingsNtB5_15McpSettingsPage3new(mut a0: *mut u64, mut a1: *mut struct_16, mut a2: u64)
{
  let mut v1: u64; // d0 | stack - 0xf8
  let mut v2: *mut [u8; 16]; // x0 | x22
  let mut v3: [u8; 16]; // d0 | q0 | x1:x0
  let mut v4: u64; // q0 | stack - 0xf0
  let mut v5: [u8; 16]; // d1 | q0 | q1 | ram 0x107801850 | stack - 0xe8
  let mut v6: u64; // d0 | stack - 0xd8
  let mut v7: u64; // q0 | stack - 0xd0
  let mut v8: u8; // stack - 0xc8
  let mut v9: [u8; 7]; // stack - 0xc7
  let mut v10: u64; // q1 | stack - 0xc0
  let mut v11: u8; // stack - 0xb8
  let mut v12: [u8; 7]; // stack - 0xb7
  let mut v13: u64; // q0 | stack - 0xb0
  let mut v14: u8; // stack - 0xa8
  let mut v15: [u8; 7]; // stack - 0xa7
  let mut v16: u64; // q1 | stack - 0xa0
  let mut v17: u64; // d0 | stack - 0x98
  let mut v18: u64; // d0 | q0 | stack - 0x90
  let mut v19: u64; // d1 | q0 | stack - 0x88
  let mut v20: struct_16; // d0 | q1 | stack - 0x80
  let mut v21: *mut [u8; 16]; // q0 | stack - 0x70 | x0 | x22
  let mut v22: u32; // stack - 0x68
  let mut v23: u32; // stack - 0x64
  let mut v24: u64; // q1 | stack - 0x60
  let mut v25: u64; // d0 | stack - 0x58
  let mut v26: u64; // q0 | stack - 0x50
  let mut v27: u8; // stack - 0x48
  let mut v28: [u8; 7]; // stack - 0x47
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v2 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x40,8) as *mut [u8; 16];
  if v2 != core::ptr::null_mut__ {
    *(v2[1] as *mut u64) = 0;
    *(&mut v2[1][8] as *mut u64) = 0;
    v3._8_8_ = 1;
    v3._0_8_ = 1;
    *v2 = v3._0_16_;
    v3._0_16_ = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCs8hsSsqM5tuH_9delta_app12mcp_settings15McpSettingsPageE7observeNtNtCsf6Ugp14WWaS_9delta_app13cloud_session12CloudSessionNCNvMs1_BV_BT_3new0EBX_(a2,a1);
    __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(v3._0_16_,0),SUB168(v3._0_16_,8));
    v3._0_16_ = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCs8hsSsqM5tuH_9delta_app12mcp_settings15McpSettingsPageE14observe_globalNtCse8sEpx4w0MC_14delta_settings8SettingsNCNvMs1_BV_BT_3news_0EBX_(a2);
    __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(v3._0_16_,0),SUB168(v3._0_16_,8));
    v18 = (*a1).field_0x0;
    v19 = (*a1).field_0x8;
    v20 = a1[1];
    v1 = 0;
    v4 = 1;
    v5._0_16_ = dat_107801850;
    v21 = v2;
    v27 = 0;
    v14 = 0xff;
    v22 = 0;
    v8 = 0xff;
    v11 = 0xff;
    __RNvMs1_NtCs8hsSsqM5tuH_9delta_app12mcp_settingsNtB5_15McpSettingsPage19refresh_mcp_servers(&mut v1,a2);
    a0[0x10] = v20.field_0x8;
    a0[0x11] = v21 as u64;
    a0[0x12] = CONCAT44(v23,v22);
    a0[0x13] = v24;
    a0[0x14] = v25;
    a0[0x15] = v26;
    a0[0x16] = CONCAT71(v28,v27);
    a0[8] = CONCAT71(v12,v11);
    a0[9] = v13;
    a0[10] = CONCAT71(v15,v14);
    a0[0xb] = v16;
    a0[0xc] = v17;
    a0[0xd] = v18;
    a0[0xe] = v19;
    a0[0xf] = v20.field_0x0;
    *a0 = v1;
    a0[1] = v4;
    a0[2] = v5._0_8_;
    a0[3] = v5._8_8_;
    a0[4] = v6;
    a0[5] = v7;
    a0[6] = CONCAT71(v9,v8);
    a0[7] = v10;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x40); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
