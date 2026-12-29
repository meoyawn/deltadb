// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_headless::build_turn_observer
// Address: 0x1019297f8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsltTK35yF6pL_14delta_headless19build_turn_observer(mut a0: *mut struct_62, mut a1: *mut (), mut a2: *mut (), mut a3: u64, mut a4: u64, mut a5: u64, mut a6: *mut ())
{
  let mut v1: i64; // x10
  let mut v2: i64; // x12 | x9
  let mut v3: bool; // tmp
  let mut v4: [u8; 16]; // q0 | q1 | q2 | ram 0x107d96e80 | ram 0x1095c8c70 | stack - 0x2af8 | stack - 0x2b00 | stack - 0x7e90 | x1:x0
  let mut v5: [u8; 5152]; // stack - 0x54e8
  let mut v6: [u8; 5168]; // stack - 0x6918
  let mut v7: [u8; 3600]; // stack - 0x7e70
  let mut v8: [u8; 312]; // stack - 0x6a50
  let mut v9: u64; // stack - 0x2b60
  let mut v10: [u8; 32]; // stack - 0x14a8
  let mut v11: [u8; 8]; // stack - 0x2b08
  let mut v12: [u8; 8]; // stack - 0x14c8
  let mut v13: [u32; 2]; // stack - 0x1488
  let mut v14: [u8; 5168]; // stack - 0x3f90
  let mut v15: u64; // stack - 0x2ae8
  let mut v16: *mut u64; // stack - 0x40c8 | x0
  let mut v17: *mut u64; // x0 | x1 | x20 | x8 | x9
  let mut v18: *mut i64; // x0 | x26
  let mut v19: *mut [u8; 16]; // x0 | x24
  let mut v20: *mut [u8; 16]; // x0 | x25
  let mut v21: *mut (); // x0 | x20
  let mut v22: u64; // x22 | x8
  let mut v23: i64; // x12 | x9
  let mut v24: u64; // x22 | x8
  let mut v25: u32; // w23
  let mut v26: *mut [u8; 16]; // x0 | x25
  let mut v27: i64; // stack - 0x2b00 | tmp_ldxn | x26 | x8
  let mut v28: *mut u8; // x27
  let mut v29: i64; // xzr
  let mut v30: [u8; 16]; // d0 | q0
  let mut v31: u64; // d1
  let mut v32: [u8; 16]; // q1
  let mut v33: u64; // q1
  let mut v34: [u8; 16]; // q2
  let mut v35: [u8; 16]; // q4
  let mut v36: u64; // stack - 0x7060
  let mut v37: u64; // stack - 0x40c0
  let mut v38: u64; // stack - 0x2b58
  let mut v39: u64; // stack - 0x2b50
  let mut v40: i64; // stack - 0x2b28 | x0 | x25
  let mut v41: i64; // stack - 0x2b20 | x1 | x26
  let mut v42: u64; // stack - 0x2b18 | x22 | x3
  let mut v43: u64; // stack - 0x2b10 | stack - 0x7e78 | x10 | x2
  let mut v44: i64; // stack - 0x2b00 | x8
  let mut v45: u64; // stack - 0x2af8
  let mut v46: u64; // stack - 0x2af0 | x8
  let mut v47: *mut *const (); // stack - 0x2ae0
  let mut v48: *mut (); // stack - 0x14d0 | x19 | x5
  let mut v49: i64; // stack - 0x14c0 | x0
  let mut v50: [u8; 16]; // q0 | q2 | ram 0x107d96e80 | stack - 0x1480 | stack - 0x7e90
  let mut v51: u64; // d0 | stack - 0x1470
  
  v36 = 0;
  __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v5);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v17 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(8,8) as *mut u64;
  if v17 != core::ptr::null_mut__ { // branch-flip
    v28 = v5;
    *v17 = a5;
    v16 = v17;
    v37 = 0x1095c9538;
    memcpy(v6,v5,0x1430);
    v18 = (*dat_1099fcff8)() as *mut i64;
    if *(&mut v18[2] as *mut u8) != 0x1 {
      /* kuna: unstructured goto to label_1019299b8 */ panic!("kuna: unstructured goto to label_1019299b8");
    }
    v40 = *v18;
    v41 = v18[1];
  }
  else {
    v18 = __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,8) as *mut i64;
// label_1019299b8:
    v4._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v41 = SUB168(v4._0_16_,8);
    v40 = SUB168(v4._0_16_,0);
    v18[1] = v41;
    *(&mut v18[2] as *mut u8) = 1;
  }
  *v18 = v40 + 1;
  memcpy(v7,a1,0x1420);
  memcpy(v8,a2,0x138);
  memcpy(v5,v7,0x2988);
  v4._0_16_ = dat_1095c8c70;
  *(&mut v28[0x29a0] as *mut [u8; 16]) = dat_1095c8c60;
  v9 = 0;
  v38 = 8;
  v39 = 0;
  *(&mut v28[0x29b0] as *mut [u8; 16]) = v4._0_16_;
  *((a6 as i64 + 0x568) as *mut i64) = *((a6 as i64 + 0x568) as *mut i64) + 1;
  v27 = *((a6 as i64 + 0x48) as *mut i64);
  v42 = a4; // branch-flip
  v43 = a3;
  if *((v27 + 0x10) as *mut i64) != 0 {
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock19lock_exclusive_slow(v27 + 0x10);
    v24 = *((v27 + 0x28) as *mut u64);
    v22 = *((v27 + 0x30) as *mut u32) as u64;
    if v24 <= v22 {
// label_1019299f8:
      if 0xfffffffe < v24 {
        __RINvNtCs82bWklYMk3w_3std9panicking11begin_panicReEB4_(_SlotMap_is_fullworktree_not_foundfile_backed_buffer_inode_must_have_a_file_pathdeltadb::client_,0xf,0x1095c9568); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      if v24 == *((v27 + 0x18) as *mut u64) {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc2RcDG1_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTRL2_DNtNtB1b_3any3AnyEL_NtNtCsknDSj2gI8Pz_4gpui6window13DispatchPhaseQL1_NtB2b_6WindowQL0_NtNtB2d_3app3AppEEp6OutputuEL_EE8grow_oneB2d_(v27 + 0x18);
      }
      v17 = (*((v27 + 0x20) as *mut i64) + v24 * 0x10) as *mut u64;
      v25 = 1;
      *v17 = 1;
      *(&mut v17[1] as *mut u32) = 1;
      *((v27 + 0x28) as *mut u64) = v24 + 1;
      *((v27 + 0x30) as *mut i32) = v24 as i32 + 1;
      /* kuna: unstructured goto to label_101929a3c */ panic!("kuna: unstructured goto to label_101929a3c");
    }
  }
  else {
    *((v27 + 0x10) as *mut i64) = 8;
    v24 = *((v27 + 0x28) as *mut u64);
    v22 = *((v27 + 0x30) as *mut u32) as u64;
    if v24 <= v22 {
      /* kuna: unstructured goto to label_1019299f8 */ panic!("kuna: unstructured goto to label_1019299f8");
    }
  }
  v17 = (*((v27 + 0x20) as *mut i64) + v22 * 0x10) as *mut u64;
  v25 = *(&mut v17[1] as *mut u32) | 1;
  *((v27 + 0x30) as *mut u32) = *(v17 as *mut u32);
  *v17 = 1;
  *(&mut v17[1] as *mut u32) = v25;
  v24 = v22;
// label_101929a3c:
  v26 = &mut v9 as *mut [u8; 16];
  *((v27 + 0x34) as *mut i32) = *((v27 + 0x34) as *mut i32) + 1;
  v18 = (v27 + 0x10) as *mut i64;
  if *v18 == 8 {
    *v18 = v29;
    /* kuna: unstructured goto to label_101929a60 */ panic!("kuna: unstructured goto to label_101929a60");
  }
// label_101929d54:
  __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock21unlock_exclusive_slow(v18,0);
// label_101929a60:
  v4._0_16_ = dat_107d96e80;
  v27 = *((a6 as i64 + 0x48) as *mut i64);
  loop {
    v23 = *((v27 + 8) as *mut i64);
// label_101929a70:
    if v23 != -1 {
      if 0 <= v23 {
        /* kuna: unstructured goto to label_101929a7c */ panic!("kuna: unstructured goto to label_101929a7c");
      }
      v15 = 0x1095c9060;
      v47 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsltTK35yF6pL_14delta_headless;
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x109379724,&mut v15,0x1095c9070);
      /* kuna: unstructured goto to label_101929d30 */ panic!("kuna: unstructured goto to label_101929d30");
    }
    InstructionSynchronizationBarrier();
  }
// label_101929a7c:
  v1 = v23 + 1;
  v2 = *((v27 + 8) as *mut i64);
  v3 = v2 != v23;
  v23 = v2;
  if v3 {
    /* kuna: unstructured goto to label_101929a70 */ panic!("kuna: unstructured goto to label_101929a70");
  }
  *((v27 + 8) as *mut i64) = v1;
  *(&mut v28[0x29e0] as *mut u32) = v25;
  *(&mut v28[0x29e4] as *mut u32) = v24 as u32;
  *(&mut v28[0x29f0] as *mut [u8; 16]) = dat_107d96e80;
  v44 = v27;
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v10,v11);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(v12,v11);
  v48 = a6;
  memcpy(v13,v5,0x1420);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v19 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x60,8) as *mut [u8; 16];
  if v19 != core::ptr::null_mut__ { // branch-flip
    v30._8_8_ = 1;
    v30._0_8_ = 1;
    v31 = *(v26[2] as *mut u64);
    v33 = *((v26[2] as i64 + 8) as *mut u64);
    v34 = v26[3];
    v35 = *v26;
    v19[2] = v26[1];
    *(v19[3] as *mut u64) = v31;
    *(&mut v19[3][8] as *mut u64) = v33;
    v32 = v26[4];
    v19[4] = v34;
    v19[5] = v32;
    *v19 = v30._0_16_;
    v19[1] = v35;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v20 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1440,8) as *mut [u8; 16];
    if v20 != core::ptr::null_mut__ {
      *(*v20 as *mut u64) = 1;
      *((*v20 as i64 + 8) as *mut u64) = 1;
      memcpy(&mut v20[1],v14,0x1430);
      __RNvMs0_NtCs9gzNNEMJy83_12delta_runner4turnNtB5_18ThreadTurnObserver3new(&mut v15,v13,&mut v16,a3,v19,0x1095c8d38,v20,0x1095c8d78);
      if v49 != -1 {
        v27 = *((v49 + 8) as *mut i64);
        *((v49 + 8) as *mut i64) = v27 + -1;
        LORelease();
        if v27 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49,0x50,8);
        }
      }
      if *((a6 as i64 + 0x148) as *mut i64) != 0 { // branch-flip
        v51 = *((*((a6 as i64 + 0x140) as *mut i64) + *((a6 as i64 + 0x148) as *mut i64) * 8 + -8) as *mut u64);
      }
      else {
        v51 = 0;
      }
      *(&mut v28[0x4080] as *mut u64) = *(&mut v28[0x4040] as *mut u64);
      *(&mut v28[0x4088] as *mut u64) = *(&mut v28[0x4048] as *mut u64);
      *(&mut v28[0x4090] as *mut [u8; 16]) = *(&mut v28[0x4050] as *mut [u8; 16]);
      v50._0_16_ = v4._0_16_;
      v13[0] = 5;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(a6,v13);
      v4._8_8_ = v45;
      v4._0_8_ = v44;
      *&mut (*a0).field_0x8 = v4._0_16_;
      (*a0).field_0x18 = v46;
      __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtNtCsknDSj2gI8Pz_4gpui3app10entity_map8EntityIduNtCs6jCfxCDgVeX_10rustc_hash13FxBuildHasherE6insertCsltTK35yF6pL_14delta_headless(a6 as i64 + 0x58,v25,v24);
      (*a0).field_0x0 = v25;
      (*a0).field_0x4 = v24 as u32;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v21 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1618,8) as *mut ();
      v26 = v20;
      if v21 != core::ptr::null_mut__ {
        memcpy(v21,&mut v15,0x1618);
        v4._0_16_ = __RNvMs_NtCsbVEi6q7nGrQ_7slotmap9secondaryINtB4_12SecondaryMapNtNtNtCsknDSj2gI8Pz_4gpui3app10entity_map8EntityIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtCs8Mbv00yxnRz_4core3any3AnyEL_EE6insertCsltTK35yF6pL_14delta_headless(a6 as i64 + 0x28,v25,v24,v21,0x1095c8bc8);
        v17 = SUB168(v4._0_16_,8);
        if SUB168(v4._0_16_,0) != 0 {
          if *v17 as *mut *const () != core::ptr::null_mut__ {
            (*(*v17 as *mut *const ()))();
          }
          if v17[1] != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(SUB168(v4._0_16_,0),v17[1],v17[2]);
          }
        }
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(a6);
        return;
      }
      /* kuna: unstructured goto to label_101929d48 */ panic!("kuna: unstructured goto to label_101929d48");
    }
  }
  else {
// label_101929d30:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x60);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x1440);
// label_101929d48:
  v18 = __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x1618) as *mut i64;
  /* kuna: unstructured goto to label_101929d54 */ panic!("kuna: unstructured goto to label_101929d54");
}
