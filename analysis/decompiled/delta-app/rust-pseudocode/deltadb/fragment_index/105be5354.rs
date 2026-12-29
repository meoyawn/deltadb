// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::fragment_index::FragmentIndex<deltadb::delta::DeltaId, delta_collections::allocator::ArcAllocator>>::apply_aliased_edit_with_payload_ranges::<deltadb::storage::StorageAllocator, alloc::vec::Vec<(core::ops::range::Range<usize>, core::ops::range::Range<usize>)>>
// Address: 0x105be5354; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE38apply_aliased_edit_with_payload_rangesNtNtB8_7storage16StorageAllocatorINtNtCshxvaOLs88l5_5alloc3vec3VecTINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEB49_EEEB8_(mut a0: *mut u64, mut a1: u64, mut a2: *mut [u8; 16], mut a3: *mut u64, mut a4: u64) // return-dupe x2
{
  let mut v1: u64; // stack - 0x120 | stack - 0xa8 | x25 | x27 | x8
  let mut v2: *mut *mut *mut u64; // stack - 0x128 | x19
  let mut v3: *mut *mut *mut u64; // stack - 0x128 | x19
  let mut v4: [u8; 16]; // d0 | q0 | stack - 0x98 | stack - 0xa0 | w8 | x9
  let mut v5: i64; // x0
  let mut v6: i64; // x4
  let mut v7: u32; // w3 | w8
  let mut v8: *mut u64; // x9
  let mut v9: *mut u64; // x9
  let mut v10: u64; // stack - 0x120 | x8
  let mut v11: u64; // stack - 0xa8 | x27
  let mut v12: [u8; 16]; // d1 | q1 | stack - 0x88 | stack - 0x90 | x10 | x8
  let mut v13: [u8; 16]; // q0 | stack - 0x80
  
  v4._8_8_ = a3[1];
  v4._0_8_ = v4._8_8_;
  v12._8_8_ = v4._8_8_ + a3[2] * 0x20;
  v12._0_8_ = *a3;
  __RINvYINtNtNtCshxvaOLs88l5_5alloc3vec9into_iter8IntoIterTINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEBS_EENtNtNtNtBZ_4iter6traits8iterator8Iterator7collectINtCsbBzRLphz2l6_8smallvec8SmallVecABR_j4_EECs3D23YHuNlAj_7deltadb(&mut v3,v4);
  v1 = v10;
  v2 = v3;
  if v11 <= 4 {
    v1 = v11;
    v2 = &mut v3 as *mut *mut *mut u64;
  }
  v5 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(a4);
  if *((v5 + 0x10) as *mut u32) != 0 { // branch-flip
    v7 = 0;
    v6 = 0;
    v8 = (v5 + 0x18) as *mut u64;
    loop {
      v9 = &mut v8[2];
      v7 |= *v8 as u32;
      v6 = v8[1] + v6;
      v8 = v9;
      if !(v9 != &mut ((v5 + 0x18) as *mut u64)[*((v5 + 0x10) as *mut u32) as u64 * 2]) {
        break;
      }
    }
    v7 &= 1;
  }
  else {
    v6 = 0;
    v7 = 0;
  }
  __RINvNtCs3D23YHuNlAj_7deltadb14fragment_index20validate_edit_rangesINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtNtB1b_5slice4iter4IterTINtNtNtB1b_3ops5range5RangejEB2i_EENCINvNtB2_9edit_plan30apply_edit_with_payload_rangesNtNtB4_5delta7DeltaIdNtNtB4_7storage16StorageAllocatorB42_E0EEB4_(v4,a2,v2,&mut v2[v1 * 4],v7,v6);
  if v4[8] != 0x2 { // branch-flip
    a0[1] = v4._0_8_;
    a0[2] = v4._8_8_;
    a0[3] = v12._0_8_;
    a0[4] = v12._8_8_;
    *(&mut a0[5] as *mut [u8; 16]) = v13._0_16_;
    *a0 = 1;
    if v11 <= 4 {
      return;
    }
  }
  else {
    v4._0_16_ = *a2;
    v12._0_16_ = a2[1];
    __RINvNtNtCs3D23YHuNlAj_7deltadb14fragment_index9edit_plan17apply_ranged_editNtNtB6_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB6_7storage16StorageAllocatorEB6_(a0,a1,a4,v4,v2,v1,1);
    if v11 <= 4 {
      return;
    }
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v11 << 5,8);
  return;
}
