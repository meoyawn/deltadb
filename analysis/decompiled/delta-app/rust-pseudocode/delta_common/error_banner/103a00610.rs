// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::error_banner::CountdownTooltip>::new
// Address: 0x103a00610; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs5_NtCs5yj3heXl1W2_12delta_common12error_bannerNtB5_16CountdownTooltip3new(mut a0: *mut (), mut a1: u64, mut a2: u32, mut a3: *mut struct_163, mut a4: *mut ()) // return-dupe x2
{
  let mut v1: u32; // w25
  let mut v2: u32; // w26
  let mut v3: [u8; 16]; // q0 | stack - 0x88 | stack - 0x90 | x1:x0
  let mut v4: [u8; 32]; // stack - 0x138
  let mut v5: u64; // d1 | stack - 0xd0
  let mut v6: u64; // d8 | stack - 0xf0
  let mut v7: u32; // stack - 0xb0
  let mut v8: u64; // stack - 0x118 | x0
  let mut v9: i64; // tmp_ldxn | x0 | x8
  let mut v10: i64; // tmp_ldxn | x8
  let mut v11: *mut u64; // x0
  let mut v12: u64; // stack - 0x110 | x1
  let mut v13: u64; // stack - 0x108 | x0 | x23
  let mut v14: u32; // stack - 0x100 | w1 | w22
  let mut v15: *mut (); // stack - 0xf8 | x21 | x3
  let mut v16: i64; // stack - 0xe8 | x24
  let mut v17: [u8; 16]; // q0 | stack - 0xe0
  let mut v18: u64; // q1 | stack - 0xc8
  let mut v19: [u8; 16]; // q2 | stack - 0xc0
  let mut v20: u32; // stack - 0xac
  let mut v21: [u8; 16]; // d1 | q0 | q1 | ram 0x1082984d8 | stack - 0xa8
  let mut v22: u64; // d0 | q1 | stack - 0x98
  let mut v23: u64; // d1 | d8 | stack - 0x90 | stack - 0xd0 | stack - 0xf0
  let mut v24: i64; // q1 | stack - 0x88 | stack - 0xc8 | stack - 0xe8 | x24
  let mut v25: [u8; 16]; // q0 | q1 | q2 | stack - 0x80 | stack - 0xc0 | stack - 0xe0
  
  *((a4 as i64 + 0x568) as *mut i64) = *((a4 as i64 + 0x568) as *mut i64) + 1;
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtNtCs5yj3heXl1W2_12delta_common12error_banner16CountdownTooltipEB1a_(v4,a4 as i64 + 0x28);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v5,v4);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v6,v4);
  v15 = a4;
  if (v16 == -1 || (v9 = *((v16 + 8) as *mut i64), *((v16 + 8) as *mut i64) = v9 + 1, 0 <= v9)) {
    v1 = (*a3).field_0x0;
    v2 = (*a3).field_0x4;
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v7,a3);
    v23 = v6;
    v24 = v16;
    v25._0_16_ = v17._0_16_;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v11 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x40,8) as *mut u64;
    if v11 != core::ptr::null_mut__ {
      *v11 = CONCAT44(v20,v7);
      v11[1] = v21._0_8_;
      v11[2] = v21._8_8_;
      v11[3] = v22;
      v3._8_8_ = v24;
      v3._0_8_ = v23;
      *(&mut v11[4] as *mut [u8; 16]) = v3._0_16_;
      *(&mut v11[6] as *mut [u8; 16]) = v25._0_16_;
      v3._0_16_ = __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App12new_observer(a4,v1,v2,v11,0x10975c898);
      v12 = SUB168(v3._0_16_,8);
      v8 = SUB168(v3._0_16_,0);
      v13 = a1;
      v14 = a2;
      if v16 != -1 {
        v9 = *((v16 + 8) as *mut i64);
        *((v16 + 8) as *mut i64) = v9 + -1;
        LORelease();
        if v9 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,0x50,8);
        }
      }
      if *((a4 as i64 + 0x148) as *mut i64) != 0 { // branch-flip
        v22 = *((*((a4 as i64 + 0x140) as *mut i64) + *((a4 as i64 + 0x148) as *mut i64) * 8 + -8) as *mut u64);
      }
      else {
        v22 = 0;
      }
      v23 = v5;
      v24 = v18;
      v25._0_16_ = v19._0_16_;
      v21._0_16_ = dat_1082984d8;
      v7 = 5;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(a4,&mut v7);
      __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtCs5yj3heXl1W2_12delta_common12error_banner16CountdownTooltipEB19_(a0,a4 as i64 + 0x28,v4,&mut v8);
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(a4);
      *((a0 as i64 + 0x20) as *mut *mut *const ()) = __RINvNtNtCsknDSj2gI8Pz_4gpui4view8any_view6renderNtNtCs5yj3heXl1W2_12delta_common12error_banner16CountdownTooltipEBO_;
      *((a0 as i64 + 0x28) as *mut *mut u8) = _delta_common::error_banner::CountdownTooltipthread_scenario_item_filters_excluded_every_item_kind_;
      *((a0 as i64 + 0x30) as *mut u64) = 0x2c;
      __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(a3);
      v9 = (*a3).field_0x8;
      if v9 == -1 {
        return;
      }
      v10 = *((v9 + 8) as *mut i64);
      *((v9 + 8) as *mut i64) = v10 + -1;
      LORelease();
      if v10 != 1 {
        return;
      }
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,0x50,8);
      return;
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x40);
  }
  (*(SoftwareBreakpoint(1,0x103a00830) as *mut *const ()))(); // jump-as-call
  return;
}
