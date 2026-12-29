// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::fragment_index::FragmentIndex<deltadb::delta::DeltaId, delta_collections::allocator::ArcAllocator>>::apply_aliased_edit_with_payload_ranges::<deltadb::storage::StorageAllocator, alloc::vec::Vec<(core::ops::range::Range<usize>, core::ops::range::Range<usize>)>>
// Address: 0x105be5354; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE38apply_aliased_edit_with_payload_rangesNtNtB8_7storage16StorageAllocatorINtNtCshxvaOLs88l5_5alloc3vec3VecTINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEB49_EEEB8_(unsigned long *a0,unsigned long a1,char (*a2)[16],unsigned long *a3,unsigned long a4) // return-dupe x2
{
  unsigned long v1; // stack - 0x120 | stack - 0xa8 | x25 | x27 | x8
  unsigned long ***v2; // stack - 0x128 | x19
  unsigned long ***v3; // stack - 0x128 | x19
  char v4 [16]; // d0 | q0 | stack - 0x98 | stack - 0xa0 | w8 | x9
  long v5; // x0
  long v6; // x4
  unsigned int v7; // w3 | w8
  unsigned long *v8; // x9
  unsigned long *v9; // x9
  unsigned long v10; // stack - 0x120 | x8
  unsigned long v11; // stack - 0xa8 | x27
  char v12 [16]; // d1 | q1 | stack - 0x88 | stack - 0x90 | x10 | x8
  char v13 [16]; // q0 | stack - 0x80
  
  *(long *)&v4[8] = a3[1];
  *(unsigned long *)v4 = *(long *)&v4[8];
  *(unsigned long *)&v12[8] = *(long *)&v4[8] + a3[2] * 0x20;
  *(unsigned long *)v12 = *a3;
  __RINvYINtNtNtCshxvaOLs88l5_5alloc3vec9into_iter8IntoIterTINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEBS_EENtNtNtNtBZ_4iter6traits8iterator8Iterator7collectINtCsbBzRLphz2l6_8smallvec8SmallVecABR_j4_EECs3D23YHuNlAj_7deltadb(&v3,v4);
  v1 = v10;
  v2 = v3;
  if (v11 <= 4) {
    v1 = v11;
    v2 = (unsigned long ***)&v3;
  }
  v5 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(a4);
  if (*(unsigned int *)(v5 + 0x10)) { // branch-flip
    v7 = 0;
    v6 = 0;
    v8 = (unsigned long *)(v5 + 0x18);
    do {
      v9 = &v8[2];
      v7 |= (unsigned int)*v8;
      v6 = v8[1] + v6;
      v8 = v9;
    } while (v9 != &((unsigned long *)(v5 + 0x18))[*(unsigned int *)(v5 + 0x10) * 2UL]);
    v7 &= 1;
  }
  else {
    v6 = 0;
    v7 = 0;
  }
  __RINvNtCs3D23YHuNlAj_7deltadb14fragment_index20validate_edit_rangesINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtNtB1b_5slice4iter4IterTINtNtNtB1b_3ops5range5RangejEB2i_EENCINvNtB2_9edit_plan30apply_edit_with_payload_rangesNtNtB4_5delta7DeltaIdNtNtB4_7storage16StorageAllocatorB42_E0EEB4_(v4,a2,v2,&v2[v1 * 4],v7,v6);
  if (v4[8] != '\x02') { // branch-flip
    a0[1] = *(unsigned long *)v4;
    a0[2] = *(unsigned long *)&v4[8];
    a0[3] = *(unsigned long *)v12;
    a0[4] = *(unsigned long *)&v12[8];
    *(char (*)[16])&a0[5] = *(unsigned __int128 *)v13;
    *a0 = 1;
    if (v11 <= 4)
      return;
  }
  else {
    *(unsigned __int128 *)v4 = *a2;
    *(unsigned __int128 *)v12 = a2[1];
    __RINvNtNtCs3D23YHuNlAj_7deltadb14fragment_index9edit_plan17apply_ranged_editNtNtB6_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB6_7storage16StorageAllocatorEB6_(a0,a1,a4,v4,v2,v1,1);
    if (v11 <= 4)
      return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v11 << 5,8);
  return;
}
