// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::presence::actor_groups_with_unresolved_collaborators
// Address: 0x1029e6020; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8IpwkmZUuEM_11thread_view8presence42actor_groups_with_unresolved_collaborators(mut a0: *mut struct_113, mut a1: *mut i64, mut a2: *mut struct_114, mut a3: u64)
{
  let mut v1: i64; // d0 | stack - 0x70 | stack - 0xd0 | x9
  let mut v2: *mut i64; // stack - 0xa8 | x10 | x24 | x8
  let mut v3: [u8; 16]; // d0 | q0 | ram 0x109652698 | stack - 0x70 | x22
  let mut v4: u8; // stack - 0x41
  let mut v5: *mut i64; // stack - 0xa8 | x24 | x8
  let mut v6: i64; // q0 | x1 | x21
  let mut v7: *mut i64; // x22 | x8
  let mut v8: *mut i64; // x22
  let mut v9: u64; // stack - 0x60 | x23
  let mut v10: i64; // d0 | q0
  let mut v11: i64; // q0 | stack - 0x68 | stack - 0xc8 | x9
  let mut v12: [u8; 16]; // q1 | stack - 0x60 | stack - 0xc0
  let mut v13: *mut i64; // stack - 0xa0 | x11 | x8
  let mut v14: *mut i64; // stack - 0x98 | x10
  let mut v15: i64; // stack - 0x90 | x9
  let mut v16: i64; // stack - 0x88 | x12
  let mut v17: u64; // stack - 0x80 | x2 | x22
  let mut v18: *mut u8; // sp | stack - 0x78 | x8
  let mut v19: [u8; 16]; // q1 | ram 0x1096526a8 | stack - 0x60 | x23 | x8
  
  v5 = a1[1] as *mut i64;
  v6 = a1[2];
  v13 = &mut v5[v6 * 3];
  v3._0_16_ = dat_109652698;
  v19._0_16_ = dat_1096526a8;
  v14 = core::ptr::null_mut__;
  v16 = 0;
  v2 = v5;
  __RINvXs_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters6copiedINtB5_6CopiedINtNtB7_7flatten7FlattenINtNtNtBb_5slice4iter4IterINtCsbBzRLphz2l6_8smallvec8SmallVecANtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidj1_EEEENtNtNtB9_6traits8iterator8Iterator4folduNCINvNtB7_3map8map_foldB2q_TB2q_uEuNCINvXs8_NtCs3fRkGY2FHAU_9hashbrown3setINtB4z_7HashSetB2q_INtNtBb_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEINtNtB3h_7collect6ExtendB2q_E6extendBP_E0NCINvNvB3d_8for_each4callB4i_NCINvXs1i_NtB4B_3mapINtB7J_7HashMapB2q_uB5m_EIB6s_B4i_E6extendINtB3W_3MapBP_B4q_EE0E0E0ECs8IpwkmZUuEM_11thread_view(&mut v2,v3);
  v1 = v3._0_8_;
  v11 = v3._8_8_;
  v12._0_16_ = v19._0_16_;
  v2 = (*a2).field_0x0;
  v15 = v2 as i64 + (*a2).field_0x8 + 1;
  v14 = &mut v2[1];
  v10 = *v2;
  v13 = (CONCAT17(-(0 <= v10),CONCAT16(-(b'\0' <= (((v10 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v10 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v10 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v10 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v10 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v10 as u64) >> 8) as u8)),-(b'\0' <= (v10 as u8))))))))) & 0x8080808080808080) as u64;
  v16 = (*a2).field_0x18;
  v17 = a3;
  v18 = &mut v1;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6filter6FilterINtNtB2h_6copied6CopiedINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set4IterB11_EENCNvNtCs8IpwkmZUuEM_11thread_view8presence42actor_groups_with_unresolved_collaborators0EE9from_iterB4x_(v3,&mut v2);
  v7 = v3._8_8_ as *mut i64;
  v9 = v19._0_8_;
  if 2 <= (v19._0_8_ as u64) {
    if 0x15 <= (v19._0_8_ as u64) { // branch-flip
      __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort8unstable7ipnsortNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidNvYBT_NtNtB8_3cmp10PartialOrd2ltECsd3o7nXBhynO_6thread(v3._8_8_,v19._0_8_,&mut v4);
    }
    else {
      __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidNvYB1m_NtNtBa_3cmp10PartialOrd2ltECs8IpwkmZUuEM_11thread_view(v3._8_8_,v19._0_8_,1,&mut v4);
    }
  }
  if v9 <= ((*a1 - v6) as u64) { // branch-flip
    if v9 == 0 {
      /* kuna: unstructured goto to label_1029e6110 */ panic!("kuna: unstructured goto to label_1029e6110");
    }
  }
  else {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8IpwkmZUuEM_11thread_view(a1,v6,v9,8,0x18);
    v5 = a1[1] as *mut i64;
    v6 = a1[2];
  }
  v10 = v6 * 3;
  v6 += v9;
  v5 = &mut v5[v10 + 2];
  loop {
    v8 = &mut v7[2];
    v10 = v7[1];
    v5[-2] = *v7;
    v5[-1] = v10;
    v7 = &mut v5[3];
    *v5 = 1;
    v9 -= 1;
    v5 = v7;
    v7 = v8;
    if !(v9 != 0) {
      break;
    }
  }
// label_1029e6110:
  a1[2] = v6;
  (*a0).field_0x10 = v6;
  v6 = a1[1];
  (*a0).field_0x0 = *a1;
  (*a0).field_0x8 = v6;
  *&mut (*a0).field_0x18 = v3._0_16_;
  (*a0).field_0x28 = v19._0_8_;
  if (v11 != 0 && (v6 = v11 * 0x11 + 0x19, v6 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1 + v11 * -0x10 + -0x10,v6,8);
  }
  return;
}
