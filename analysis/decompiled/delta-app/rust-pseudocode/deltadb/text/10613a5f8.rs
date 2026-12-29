// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::text::Text<deltadb::delta::DeltaId, deltadb::storage::StorageAllocator>>::apply_edit::<deltadb::storage::StorageAllocator>
// Address: 0x10613a5f8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMs6_NtCs3D23YHuNlAj_7deltadb4textINtB6_4TextNtNtB8_5delta7DeltaIdNtNtB8_7storage16StorageAllocatorE10apply_editB15_EB8_(mut a0: *mut u64, mut a1: i64, mut a2: *mut [u8; 16], mut a3: *mut i64, mut a4: i64)
{
  let mut v1: u64; // x25
  let mut v2: u64; // x10 | x4
  let mut v3: u64; // x1
  let mut v4: *mut u8; // x26
  let mut v5: u64; // stack - 0x108 | x23
  let mut v6: u64; // stack - 0x100 | x24
  let mut v7: u64; // stack - 0xc8 | x22
  let mut v8: [u8; 16]; // d0 | q0 | stack - 0x100 | stack - 0x108 | stack - 0x138 | stack - 0x140 | stack - 0x70 | stack - 0xd0 | w8 | x22 | x24 | x25 | x4 | x8
  let mut v9: [u8; 16]; // d0 | q0 | stack - 0x110 | stack - 0x140 | w8 | x1 | x23
  let mut v10: *mut u64; // d0 | stack - 0x120 | stack - 0xb0 | stack - 0xe8 | x0 | x21
  let mut v11: i64; // x23 | x26
  let mut v12: i64; // q0 | stack - 0x118 | stack - 0xa8 | stack - 0xb8 | stack - 0xe0 | x24 | x3 | x9
  let mut v13: u64; // x25 | x8
  let mut v14: *mut u64; // x27
  let mut v15: [u8; 16]; // d1 | q0 | q1 | stack - 0x100 | stack - 0x130 | stack - 0x138 | x24
  let mut v16: i64; // q1 | stack - 0x128 | stack - 0xf0
  let mut v17: *mut u64; // d0 | stack - 0x120 | stack - 0xb0 | stack - 0xe8 | x21
  let mut v18: i64; // q0 | stack - 0x118 | stack - 0xa8 | stack - 0xe0 | x3
  let mut v19: i64; // d1 | stack - 0x130 | stack - 0xc0 | stack - 0xf8 | x8
  let mut v20: i64; // q1 | stack - 0x128 | stack - 0xb8 | stack - 0xf0 | x24 | x3 | x8
  let mut v21: *mut u64; // d0 | stack - 0x120 | stack - 0xb0 | stack - 0xe8 | x0 | x21
  let mut v22: i64; // q0 | stack - 0x118 | stack - 0xa8 | stack - 0xb8 | stack - 0xe0 | x24 | x3
  let mut v23: u64; // stack - 0x70 | x25
  
  if a4 != 0 { // branch-flip
    __RINvYINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6cloned6ClonedINtNtNtBc_5slice4iter4IterTINtNtNtBc_3ops5range5RangejEjEEENtNtNtBa_6traits8iterator8Iterator7collectINtCsbBzRLphz2l6_8smallvec8SmallVecAB1n_j4_EECs3D23YHuNlAj_7deltadb(v8,*a3 + 0x10,*a3 + 0x10 + a3[1] * 0x18);
    v4 = v8._0_8_ as *mut u8;
    if v23 <= 4 {
      v8._8_8_ = v23;
      v4 = v8;
    }
    __RINvNtNtCs3D23YHuNlAj_7deltadb14fragment_index9edit_plan10apply_editNtNtB6_5delta7DeltaIdNtNtB6_7storage16StorageAllocatorB1p_EB6_(v9,a1,a4,a2,v4,v8._8_8_);
    if 5 <= v23 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8._0_8_,v23 * 0x18,8);
    }
    if v9._0_4_ & 1 == 0 {
      v19 = v15._8_8_;
      v20 = v16;
      v8._8_8_ = v15._0_8_;
      v8._0_8_ = v9._8_8_;
      v11 = a3[3];
      v12 = v18;
      v10 = v17;
// label_10613a784:
      v21 = v10;
      v22 = v12;
      __RNvNtCs3D23YHuNlAj_7deltadb4text23selected_insertion_text(v9,a3[2] + 0x10,v11,v10,v12);
      v7 = v8._8_8_;
      if v19 != 0 {
        v11 = v19 << 5;
        v5 = v9._8_8_;
        v6 = v15._0_8_;
        v14 = (v8._8_8_ + 0x10) as *mut u64;
        v13 = 0;
        loop {
          v12 = 0;
          if v14[-2] <= v14[-1] {
            v12 = v14[-1] - v14[-2];
          }
          v3 = *v14;
          v2 = 0;
          if v3 <= v14[1] {
            v2 = v14[1] - v3;
          }
          v1 = v2 + v13;
          if ((CARRY8(v2,v13) || ((v6 as u64) < v1)) || ((v13 != v6 && (((v13 != 0 && (*((v5 + v13) as *mut u8) <= 0xbf)) || ((v1 != v6 && (*((v5 + v1) as *mut u8) <= 0xbf)))))))) {
            __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v5,v6,v13,v1,0x109947390);
            break;
          }
          v14 = &mut v14[4];
          __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtB7_7storage16StorageAllocatorE7replaceB7_(a1 + 0x118,v3,v12 + v3,v5 + v13,v2);
          v11 -= 0x20;
          v13 = v1;
          if !(v11 != 0) {
            break;
          }
        }
      }
      *(&mut a0[1] as *mut u8) = 2;
      if (v9._0_8_ != -1 && (v9._0_8_ != 0)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9._8_8_,v9._0_8_,1);
      }
      if v8._0_8_ != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v8._0_8_ << 5,8);
      }
      if v20 == 0 {
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v20 << 4,8);
      return;
    }
    *a0 = v9._8_8_;
    a0[1] = v15._0_8_;
    a0[2] = v15._8_8_;
    a0[3] = v16;
  }
  else {
    v12 = a3[1];
    v11 = *a3 + 0x10;
    v9._0_16_ = *a2;
    v15._0_16_ = a2[1];
    __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE20validate_linear_editB7_(v8,a1,v9,v11,v12);
    if v8[8] == 0x2 {
      __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtB8_7storage16StorageAllocatorE4editINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6cloned6ClonedINtNtNtB2c_5slice4iter4IterTINtNtNtB2c_3ops5range5RangejEjEEEEB8_(a1,a2,v11,v11 + v12 * 0x18);
      v11 = a3[3];
      if v11 != 0 { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v10 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
        if v10 == core::ptr::null_mut__ {
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        *v10 = 0;
        v10[1] = v11;
        v12 = 1;
      }
      else {
        v12 = 0;
        v10 = 0x8 as *mut u64;
      }
      __RNvMsa_NtCs3D23YHuNlAj_7deltadb4textNtB5_13EditTextDelta8to_patch(v8,a3);
      v20 = v12;
      /* kuna: unstructured goto to label_10613a784 */ panic!("kuna: unstructured goto to label_10613a784");
    }
    *a0 = v8._0_8_;
    a0[1] = v8._8_8_;
    a0[2] = v19;
    a0[3] = v20;
    v17 = v21;
    v18 = v22;
  }
  a0[4] = v17 as u64;
  a0[5] = v18;
  return;
}
