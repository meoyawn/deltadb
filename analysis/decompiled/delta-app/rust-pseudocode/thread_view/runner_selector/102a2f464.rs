// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread_view::runner_selector::RunnerSelector>::new
// Address: 0x102a2f464; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCs8IpwkmZUuEM_11thread_view15runner_selectorNtB5_14RunnerSelector3new(mut a0: *mut (), mut a1: *mut (), mut a2: i64, mut a3: *mut (), mut a4: *mut u64)
{
  let mut v1: [u8; 16]; // q1 | stack - 0x14a1 | stack - 0x14a8 | stack - 0x14b0 | x1:x0
  let mut v2: u8; // stack - 0x1460 | w25
  let mut v3: u64; // d0 | stack - 0x1500
  let mut v4: u64; // d0 | stack - 0x14f0
  let mut v5: i64; // stack - 0x1490 | x8
  let mut v6: *mut struct_116; // x0
  let mut v7: *mut u64; // x0 | x22
  let mut v8: i64; // tmp_ldxn | x8
  let mut v9: u64; // x24
  let mut v10: u64; // stack - 0x1468 | x26
  let mut v11: i64; // x27
  let mut v12: u64; // d8
  let mut v13: [u8; 16]; // x1:x0
  let mut v14: u64; // q0 | stack - 0x14f8
  let mut v15: u64; // q0 | stack - 0x14e8
  let mut v16: u64; // d1 | stack - 0x14e0
  let mut v17: u64; // q1 | stack - 0x14d8
  let mut v18: u64; // d1 | stack - 0x14d0
  let mut v19: u64; // q1 | stack - 0x14c8
  let mut v20: [u8; 16]; // d0 | q0 | stack - 0x145f | stack - 0x14c0
  let mut v21: u64; // d1 | stack - 0x144f | stack - 0x14b0
  let mut v22: [u8; 7]; // stack - 0x1447 | stack - 0x14a8
  let mut v23: u8; // stack - 0x1440 | stack - 0x14a1
  let mut v24: [u8; 7]; // stack - 0x143f | stack - 0x14a0
  let mut v25: i64; // stack - 0x1488 | x8
  let mut v26: u64; // stack - 0x1480 | x1
  let mut v27: u64; // stack - 0x1478 | x2
  let mut v28: u64; // stack - 0x1470 | x0
  let mut v29: u64; // stack - 0x1468 | x26
  let mut v30: u8; // stack - 0x1460 | w25
  let mut v31: [u8; 16]; // q0 | stack - 0x145f | stack - 0x14c0
  let mut v32: u64; // d1 | stack - 0x144f | stack - 0x14b0
  let mut v33: [u8; 7]; // stack - 0x1447 | stack - 0x14a8
  let mut v34: u8; // stack - 0x1440 | stack - 0x14a1
  let mut v35: [u8; 7]; // stack - 0x143f | stack - 0x14a0
  let mut v36: u64; // stack - 0x1070
  
  v36 = 0;
  v3 = 0;
  __RINvXNtCs3D23YHuNlAj_7deltadb8gpui_extINtNtNtCsknDSj2gI8Pz_4gpui3app7context7ContextNtNtCs8IpwkmZUuEM_11thread_view15runner_selector14RunnerSelectorEINtB3_10ContextExtB1k_E21observe_delta_changesNCNvMs0_B1m_B1k_3new0EB1o_(&mut v3,a4,__RNvMs3_NtCsd3o7nXBhynO_6thread7harnessNtB7_6Thread25harness_selection_changes());
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(&mut v4,a1);
  __RNvMs7_NtCsd3o7nXBhynO_6thread10subthreadsNtB7_6Thread6parent(&mut v5,a1);
  if v5 != -1 { // branch-flip
    if v5 == 3 {
      (**((v25 + 0x20) as *mut *mut *const ()))(v28,v26,v27);
    }
    v12 = a4[1];
    v11 = a4[2];
    v10 = v29;
    v2 = v30;
    v20._0_16_ = v31._0_16_;
    v21 = v32;
    v22 = v33;
    v23 = v34;
    v24 = v35;
  }
  else {
    v12 = a4[1];
    v11 = a4[2];
    v2 = 2;
  }
  if (v11 == -1 || (v8 = *((v11 + 8) as *mut i64), *((v11 + 8) as *mut i64) = v8 + 1, 0 <= v8)) {
    v9 = *a4;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v6 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x80,8) as *mut struct_116;
    if v6 != core::ptr::null_mut__ { // branch-flip
      (*v6).field_0x0 = v4;
      (*v6).field_0x8 = v15;
      (*v6).field_0x10 = v16;
      (*v6).field_0x18 = v17;
      (*v6).field_0x20 = v18;
      (*v6).field_0x28 = v19;
      v1._8_7_ = v22;
      v1._0_8_ = v21;
      v1[0xf] = v23;
      *((*v6).field_0x39 as *mut u64) = v20._0_8_;
      *(&mut (*v6).field_0x39[8] as *mut u64) = v20._8_8_;
      v8 = *((a3 as i64 + 0x10) as *mut i64);
      (*v6).field_0x30 = v10;
      (*v6).field_0x38 = v2;
      *(&mut (*v6).field_0x39[0x10] as *mut [u8; 16]) = v1._0_16_;
      (*v6).field_0x58 = CONCAT71(v24,v23);
      (*v6).field_0x60 = v12;
      (*v6).field_0x68 = v11;
      *(&mut v6[1] as *mut [u8; 16]) = *(&mut a4[3] as *mut [u8; 16]);
      v1._0_16_ = (**((a3 as i64 + 0x148) as *mut *mut *const ()))(a2 + (v8 - 1 & 0xfffffffffffffff0) + 0x10,v9,v6,0x109657968);
      v13 = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCs8IpwkmZUuEM_11thread_view15runner_selector14RunnerSelectorE14observe_globalNtNtCs5yj3heXl1W2_12delta_common13feature_flags12FeatureFlagsNCNvMs0_BV_BT_3news1_0EBX_(a4);
      memcpy(&mut v5,a1,0x1420);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x40,8) as *mut u64;
      if v7 != core::ptr::null_mut__ {
        v7[2] = 0;
        v7[3] = 0;
        *v7 = 1;
        v7[1] = 1;
        memcpy(a0,&mut v5,0x1420);
        *((a0 as i64 + 0x1430) as *mut i64) = a2;
        *((a0 as i64 + 0x1438) as *mut *mut ()) = a3;
        *((a0 as i64 + 0x1448) as *mut u64) = 0;
        *((a0 as i64 + 0x1440) as *mut *mut u64) = v7;
        *((a0 as i64 + 0x1478) as *mut u16) = 0xff00;
        *((a0 as i64 + 0x1420) as *mut u64) = v3;
        *((a0 as i64 + 0x1428) as *mut u64) = v14;
        *((a0 as i64 + 0x1458) as *mut i64) = SUB168(v1._0_16_,0);
        *((a0 as i64 + 0x1460) as *mut i64) = SUB168(v1._0_16_,8);
        *((a0 as i64 + 0x1468) as *mut i64) = SUB168(v13,0);
        *((a0 as i64 + 0x1470) as *mut i64) = SUB168(v13,8);
        return;
      }
    }
    else {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x80);
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x40);
  }
  (*(SoftwareBreakpoint(1,0x102a2f6a4) as *mut *const ()))(); // jump-as-call
  return;
}
