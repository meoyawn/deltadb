// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::invite_members_modal::InviteMembersModal>::new_email_input
// Address: 0x1002bed50; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCs8hsSsqM5tuH_9delta_app20invite_members_modalNtB4_18InviteMembersModal15new_email_input(mut a0: u64, mut a1: *mut i64)
{
  let mut v1: [u8; 32]; // stack - 0x2e8
  let mut v2: u64; // d1 | stack - 0x188
  let mut v3: [u8; 8]; // stack - 0x1a8
  let mut v4: [u32; 2]; // stack - 0x168
  let mut v5: i64; // stack - 0x1b0 | x20
  let mut v6: [u8; 16]; // q0 | stack - 0x2c8
  let mut v7: *mut i64; // stack - 0xd8 | x8
  let mut v8: *mut i64; // stack - 0x90 | x0 | x21 | x8
  let mut v9: i64; // stack - 0x1b0 | tmp_ldxn | x20 | x8
  let mut v10: i64; // tmp_ldxn | x8
  let mut v11: *mut i64; // x0 | x21
  let mut v12: i64; // tmp_ldxn | x21 | x8 | x9
  let mut v13: [u8; 16]; // q0 | stack - 0x300
  let mut v14: i64; // d8
  let mut v15: u64; // stack - 0x2b8 | x8
  let mut v16: i64; // stack - 0x1a0 | x0
  let mut v17: u64; // q1 | stack - 0x180
  let mut v18: [u8; 16]; // q2 | stack - 0x178
  let mut v19: [u8; 16]; // q1 | ram 0x106fed610 | stack - 0x160
  let mut v20: u64; // d0 | stack - 0x150
  let mut v21: u64; // d1 | stack - 0x148 | stack - 0x188
  let mut v22: u64; // q1 | stack - 0x140 | stack - 0x180
  let mut v23: [u8; 16]; // q2 | stack - 0x138 | stack - 0x178
  let mut v24: u64; // stack - 0x2b8 | stack - 0xd0 | x8
  let mut v25: u64; // stack - 0x88
  let mut v26: [u8; 8]; // q0 | stack - 0x2c8 | stack - 0xe0 | w8
  
  v14 = a1[1];
  v12 = a1[2];
  if v12 != -1 {
    v9 = *((v12 + 8) as *mut i64);
    *((v12 + 8) as *mut i64) = v9 + 1;
    if v9 < 0 {
      (*(SoftwareBreakpoint(1,0x1002bef78) as *mut *const ()))(); // jump-as-call, return-dupe
      return;
    }
  }
  v13 = *(&mut a1[3] as *mut [u8; 16]);
  v9 = *a1;
  *((v9 + 0x568) as *mut i64) = *((v9 + 0x568) as *mut i64) + 1;
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtCs6PNnNduvsdy_10text_input9TextInputECs8hsSsqM5tuH_9delta_app(v1,v9 + 0x28);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v2,v1);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(v3,v1);
  v5 = v9;
  __RNvMs2_Cs6PNnNduvsdy_10text_inputNtB5_9TextInput3new(v4,&mut v5);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v6,0x106fed6d0,0x10);
  if 0x19 <= v26[0] {
    v10 = *v7;
    *v7 = v10 + -1;
    LORelease();
    if v10 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v7);
    }
  }
  v26._0_16_ = v6._0_16_;
  v24 = v15;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v11 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut i64;
  if v11 != core::ptr::null_mut__ {
    *v11 = 1;
    v11[1] = 1;
    v11[2] = v14;
    v11[3] = v12;
    *(&mut v11[4] as *mut [u8; 16]) = v13;
    if (v8 != core::ptr::null_mut__ && (v12 = *v8, *v8 = v12 + -1, v12 + -1 == 0)) {
      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG1_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTRL2_NtCs6PNnNduvsdy_10text_input6CancelQL1_NtNtCsknDSj2gI8Pz_4gpui6window6WindowQL0_NtNtB29_3app3AppEEp6OutputuEL_E9drop_slowB1u_(&mut v8);
    }
    v8 = v11;
    v25 = 0x10951b048;
    memcpy(v6,v4,0x118);
    if v16 != -1 {
      v12 = *((v16 + 8) as *mut i64);
      *((v16 + 8) as *mut i64) = v12 + -1;
      LORelease();
      if v12 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,0x50,8);
      }
    }
    if *((v9 + 0x148) as *mut i64) != 0 { // branch-flip
      v20 = *((*((v9 + 0x140) as *mut i64) + *((v9 + 0x148) as *mut i64) * 8 + -8) as *mut u64);
    }
    else {
      v20 = 0;
    }
    v21 = v2;
    v22 = v17;
    v23._0_16_ = v18._0_16_;
    v19._0_16_ = dat_106fed610;
    v4[0] = 5;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v9,v4);
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtCs6PNnNduvsdy_10text_input9TextInputECs8hsSsqM5tuH_9delta_app(a0,v9 + 0x28,v1,v6);
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v9);
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x30);
  (*(SoftwareBreakpoint(1,0x1002bef78) as *mut *const ()))();
  return;
}
