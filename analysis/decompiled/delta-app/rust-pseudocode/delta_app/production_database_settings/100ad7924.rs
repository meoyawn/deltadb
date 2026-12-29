// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::production_database_settings::ProductionDatabaseSettingsView>::show_switch_error
// Address: 0x100ad7924; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCs8hsSsqM5tuH_9delta_app28production_database_settingsNtB4_30ProductionDatabaseSettingsView17show_switch_error(mut a0: *mut [u8; 16], mut a1: *mut (), mut a2: *mut struct_155)
{
  let mut v1: [u8; 16]; // q0 | stack - 0x168 | stack - 0x16c | stack - 0x170
  let mut v2: [u8; 16]; // q1 | stack - 0x158 | stack - 0x160
  let mut v3: [u8; 32]; // stack - 0x320
  let mut v4: u64; // d1 | stack - 0x190
  let mut v5: [u8; 8]; // stack - 0x1b0
  let mut v6: u32; // stack - 0x170
  let mut v7: [u8; 328]; // stack - 0x300
  let mut v8: i64; // stack - 0x1b8 | x20
  let mut v9: i64; // tmp_ldxn | x0 | x8
  let mut v10: i64; // tmp_ldxn | x8
  let mut v11: i64; // stack - 0x1b8 | x20
  let mut v12: i64; // stack - 0x1a8 | x0
  let mut v13: u64; // q1 | stack - 0x188
  let mut v14: [u8; 16]; // q2 | stack - 0x180
  let mut v15: u32; // stack - 0x16c
  let mut v16: u64; // stack - 0x168
  let mut v17: u64; // stack - 0x160
  let mut v18: u64; // d0 | stack - 0x158
  let mut v19: u64; // d1 | stack - 0x150 | stack - 0x190
  let mut v20: u64; // q1 | stack - 0x148 | stack - 0x188
  let mut v21: [u8; 16]; // q2 | stack - 0x140 | stack - 0x180
  
  a0[2][1] = 0;
  v11 = (*a2).field_0x0;
  *((v11 + 0x568) as *mut i64) = *((v11 + 0x568) as *mut i64) + 1;
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtNtCs5yj3heXl1W2_12delta_common12error_banner11InlineErrorECs8hsSsqM5tuH_9delta_app(v3,v11 + 0x28);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v4,v3);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(v5,v3);
  v8 = v11;
  memcpy(&mut v6,a1,0x130);
  __RNvMs3_NtCs5yj3heXl1W2_12delta_common12error_bannerNtB5_11InlineError3new(v7,&mut v6,&mut v8);
  if v12 != -1 {
    v9 = *((v12 + 8) as *mut i64);
    *((v12 + 8) as *mut i64) = v9 + -1;
    LORelease();
    if v9 == 1 {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,0x50,8);
    }
  }
  if *((v11 + 0x148) as *mut i64) != 0 { // branch-flip
    v18 = *((*((v11 + 0x140) as *mut i64) + *((v11 + 0x148) as *mut i64) * 8 + -8) as *mut u64);
  }
  else {
    v18 = 0;
  }
  v19 = v4;
  v20 = v13;
  v21._0_16_ = v14._0_16_;
  v17 = SUB168(dat_1078033f0,8);
  v16 = SUB168(dat_1078033f0,0);
  v6 = 5;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v11,&mut v6);
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtCs5yj3heXl1W2_12delta_common12error_banner11InlineErrorECs8hsSsqM5tuH_9delta_app(&mut v6,v11 + 0x28,v3,v7);
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v11);
  if *(*a0 as *mut i32) != 0 {
    __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(a0);
    v9 = *(&mut (*a0)[8] as *mut i64);
    if v9 != -1 {
      v10 = *((v9 + 8) as *mut i64);
      *((v9 + 8) as *mut i64) = v10 + -1;
      LORelease();
      if v10 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,0x50,8);
      }
    }
  }
  v1._4_4_ = v15;
  v1._0_4_ = v6;
  v1._8_8_ = v16;
  v2._8_8_ = v18;
  v2._0_8_ = v17;
  *a0 = v1._0_16_;
  a0[1] = v2._0_16_;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(v11,(*a2).field_0x8,(*a2).field_0xc);
  return;
}
