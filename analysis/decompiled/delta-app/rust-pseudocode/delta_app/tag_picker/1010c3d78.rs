// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::tag_picker::TagPicker>::new
// Address: 0x1010c3d78; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCs8hsSsqM5tuH_9delta_app10tag_pickerNtB4_9TagPicker3new(mut a0: *mut struct_158, mut a1: *mut u64, mut a2: *mut [u8; 16], mut a3: u64, mut a4: *mut i64)
{
  let mut v1: u64; // d0 | stack - 0x308
  let mut v2: [u8; 32]; // stack - 0x328
  let mut v3: u64; // d1 | stack - 0x168
  let mut v4: [u8; 8]; // stack - 0x188
  let mut v5: u64; // d0 | stack - 0x148
  let mut v6: i64; // stack - 0x190 | x24
  let mut v7: i64; // stack - 0x190 | tmp_ldxn | x24 | x8
  let mut v8: *mut u64; // x0 | x21
  let mut v9: *mut u64; // x0 | x26
  let mut v10: i64; // stack - 0xc0 | tmp_ldxn | x27 | x8
  let mut v11: u64; // q0
  let mut v12: u64; // d1
  let mut v13: u64; // q1
  let mut v14: i64; // d8 | stack - 0xc8
  let mut v15: [u8; 16]; // x1:x0
  let mut v16: u64; // q0 | stack - 0x300
  let mut v17: [u8; 16]; // q1 | stack - 0x2f8
  let mut v18: u64; // stack - 0x1f0
  let mut v19: u64; // stack - 0x1e8
  let mut v20: i64; // stack - 0x180 | x0
  let mut v21: u64; // q1 | stack - 0x160
  let mut v22: [u8; 16]; // q2 | stack - 0x158
  let mut v23: [u8; 16]; // d1 | q0 | q1 | ram 0x107bba850 | stack - 0x140
  let mut v24: u64; // d0 | q1 | stack - 0x130
  let mut v25: u64; // d1 | stack - 0x128 | stack - 0x168
  let mut v26: u64; // q1 | stack - 0x120 | stack - 0x160
  let mut v27: [u8; 16]; // q2 | stack - 0x118 | stack - 0x158
  let mut v28: [u8; 16]; // q1 | stack - 0x108
  let mut v29: [u8; 16]; // q0 | stack - 0xf8
  let mut v30: u64; // d0 | stack - 0x308 | stack - 0xe8
  let mut v31: u64; // q0 | stack - 0x300 | stack - 0xe0
  let mut v32: [u8; 16]; // q1 | stack - 0x2f8 | stack - 0xd8
  let mut v33: i64; // d8 | stack - 0xc8
  let mut v34: i64; // stack - 0xc0 | x27
  let mut v35: [u8; 16]; // q0 | stack - 0xb8
  let mut v36: *mut u64; // stack - 0xa8 | x0 | x21
  let mut v37: *mut u64; // stack - 0xa0 | x0 | x26
  let mut v38: u64; // stack - 0x98
  let mut v39: u8; // stack - 0x90
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v8 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut u64;
  if v8 != core::ptr::null_mut__ {
    v8[1] = 1;
    *(&mut v8[2] as *mut u8) = 0;
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v1,a1);
    v14 = a4[1];
    v10 = a4[2];
    if v10 != -1 {
      v7 = *((v10 + 8) as *mut i64);
      *((v10 + 8) as *mut i64) = v7 + 1;
      if v7 < 0 {
        (*(SoftwareBreakpoint(1,0x1010c4030) as *mut *const ()))(); // jump-as-call, return-dupe
        return;
      }
    }
    *v8 = 2;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut u64;
    if v9 != core::ptr::null_mut__ {
      *v9 = 1;
      v9[1] = 1;
      *(&mut v9[2] as *mut u8) = 0;
      v30 = v1;
      v31 = v16;
      v32._0_16_ = v17._0_16_;
      v35._0_16_ = *(&mut a4[3] as *mut [u8; 16]);
      v7 = *a4;
      *((v7 + 0x568) as *mut i64) = *((v7 + 0x568) as *mut i64) + 1;
      __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveINtCs799Gla8eRxL_6picker6PickerNtNtCs8hsSsqM5tuH_9delta_app10tag_picker17TagPickerDelegateEEB1F_(v2,v7 + 0x28);
      __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v3,v2);
      __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(v4,v2);
      v5 = 0;
      v23._0_16_ = ZEXT816(8);
      v24 = 0;
      v25 = 1;
      v26 = 0;
      v27._0_16_ = *a2;
      v28._0_16_ = a2[1];
      v29._0_16_ = a2[2];
      v36 = v8;
      v37 = v9;
      v38 = 0;
      v39 = 0;
      v6 = v7;
      v33 = v14;
      v34 = v10;
      __RNvMs_Cs799Gla8eRxL_6pickerINtB4_6PickerNtNtCs8hsSsqM5tuH_9delta_app10tag_picker17TagPickerDelegateE3newBG_(&mut v1,&mut v5,1,a3,&mut v6);
      v18 = 0x420c000000000001;
      v19 = 0x41c8000000000001;
      if v20 != -1 {
        v10 = *((v20 + 8) as *mut i64);
        *((v20 + 8) as *mut i64) = v10 + -1;
        LORelease();
        if v10 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,0x50,8);
        }
      }
      if *((v7 + 0x148) as *mut i64) != 0 { // branch-flip
        v24 = *((*((v7 + 0x140) as *mut i64) + *((v7 + 0x148) as *mut i64) * 8 + -8) as *mut u64);
      }
      else {
        v24 = 0;
      }
      v25 = v3;
      v26 = v21;
      v27._0_16_ = v22._0_16_;
      v23._0_16_ = dat_107bba850;
      v5 = CONCAT44(v5._4_4_,5);
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v7,&mut v5);
      __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertINtCs799Gla8eRxL_6picker6PickerNtNtCs8hsSsqM5tuH_9delta_app10tag_picker17TagPickerDelegateEEB1E_(&mut v5,v7 + 0x28,v2,&mut v1);
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v7);
      v15 = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCs8hsSsqM5tuH_9delta_app10tag_picker9TagPickerE9subscribeINtCs799Gla8eRxL_6picker6PickerNtBV_17TagPickerDelegateENtNtBa_6window12DismissEventNCNvMs_BV_BT_3news_0EBX_(a4,&mut v5);
      v11 = a1[1];
      v12 = a1[2];
      v13 = a1[3];
      (*a0).field_0x98 = *a1;
      (*a0).field_0xa0 = v11;
      (*a0).field_0xa8 = v12;
      (*a0).field_0xb0 = v13;
      (*a0).field_0xb8 = v5;
      (*a0).field_0xc0 = v23._0_8_;
      (*a0).field_0xc8 = v23._8_8_;
      (*a0).field_0xd0 = v24;
      (*a0).field_0x0 = 2;
      (*a0).field_0xd8 = v8;
      (*a0).field_0xe0 = SUB168(v15,0);
      (*a0).field_0xe8 = SUB168(v15,8);
      return;
    }
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18);
  (*(SoftwareBreakpoint(1,0x1010c4030) as *mut *const ()))();
  return;
}
