// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::text::Text<deltadb::delta::DeltaId, delta_collections::allocator::ArcAllocator>>::apply_edit::<delta_collections::allocator::ArcAllocator>
// Address: 0x1028e0bec; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMs6_NtCs3D23YHuNlAj_7deltadb4textINtB6_4TextNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE10apply_editB15_ECs8IpwkmZUuEM_11thread_view(mut a0: *mut i64, mut a1: i64, mut a2: u64, mut a3: *mut i64) // return-dupe
{
  let mut v1: u64; // x27
  let mut v2: i64; // x9
  let mut v3: u64; // x10 | x4
  let mut v4: u64; // x1
  let mut v5: i64; // stack - 0x70 | x25
  let mut v6: i64; // d0 | stack - 0xa8 | x8
  let mut v7: i64; // stack - 0x78 | x1
  let mut v8: *mut u64; // x0 | x22
  let mut v9: i64; // x20 | x22
  let mut v10: u64; // stack - 0xb0 | x23 | x8
  let mut v11: *mut u64; // x23
  let mut v12: u64; // x27 | x8
  let mut v13: i64; // x28
  let mut v14: u8; // stack - 0xa0 | w8
  let mut v15: [u8; 7]; // stack - 0x9f
  let mut v16: i64; // d1 | stack - 0x98 | x8
  let mut v17: i64; // q1 | stack - 0x90
  let mut v18: i64; // d0 | stack - 0x88
  let mut v19: i64; // q0 | stack - 0x80
  let mut v20: i64; // stack - 0x70 | x25
  let mut v21: u64; // stack - 0x68 | x26
  
  v10 = a3[1];
  v9 = *a3 + 0x10;
  __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE20validate_linear_editCs8IpwkmZUuEM_11thread_view(&mut v6,a1,a2,v9,v10);
  if v14 != 0x2 {
    *a0 = v6;
    a0[1] = CONCAT71(v15,v14);
    a0[2] = v16;
    a0[3] = v17;
    a0[4] = v18;
    a0[5] = v19;
    return;
  }
  __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE4editINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6cloned6ClonedINtNtNtB2E_5slice4iter4IterTINtNtNtB2E_3ops5range5RangejEjEEEECs8IpwkmZUuEM_11thread_view(a1,a2,v9,v9 + v10 * 0x18);
  v9 = a3[3];
  if v9 != 0 { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v8 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
    if v8 == core::ptr::null_mut__ {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    *v8 = 0;
    v8[1] = v9;
    v10 = 1;
  }
  else {
    v10 = 0;
    v8 = 0x8 as *mut u64;
  }
  __RNvMsa_NtCs3D23YHuNlAj_7deltadb4textNtB5_13EditTextDelta8to_patch(&mut v6,a3);
  __RNvNtCs3D23YHuNlAj_7deltadb4text23selected_insertion_text(&mut v7,a3[2] + 0x10,v9,v8,v10);
  if v16 != 0 {
    v5 = v20;
    v13 = v16 << 5;
    v11 = (CONCAT71(v15,v14) + 0x10) as *mut u64;
    v12 = 0;
    loop {
      v2 = 0;
      if v11[-2] <= v11[-1] {
        v2 = v11[-1] - v11[-2];
      }
      v4 = *v11;
      v3 = 0;
      if v4 <= v11[1] {
        v3 = v11[1] - v4;
      }
      v1 = v3 + v12;
      if ((CARRY8(v3,v12) || (v21 < v1)) || ((v12 != v21 && (((v12 != 0 && (*((v5 + v12) as *mut u8) <= 0xbf)) || ((v1 != v21 && (*((v5 + v1) as *mut u8) <= 0xbf)))))))) {
        __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v5,v21,v12,v1,0x10964a430);
        break;
      }
      v11 = &mut v11[4];
      __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE7replaceCs8IpwkmZUuEM_11thread_view(a1 + 0x118,v4,v2 + v4,v5 + v12,v3);
      v13 -= 0x20;
      v12 = v1;
      if !(v13 != 0) {
        break;
      }
    }
  }
  *(&mut a0[1] as *mut u8) = 2;
  if (v7 != -1 && (v7 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,v7,1);
  }
  if v6 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v15,v14),v6 << 5,8);
  }
  if v9 == 0 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v10 << 4,8); // tail-call
  return;
}
