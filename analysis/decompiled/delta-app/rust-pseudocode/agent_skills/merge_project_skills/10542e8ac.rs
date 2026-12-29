// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent_skills::merge_project_skills
// Address: 0x10542e8ac; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCswNYa5su7Pa_12agent_skills20merge_project_skills(mut a0: *mut i64, mut a1: *mut i64) // return-dupe x4
{
  let mut v1: *mut (); // x21
  let mut v2: [u8; 16]; // q0 | stack - 0x58 | stack - 0x60 | stack - 0x90 | x0 | x1 | x8
  let mut v3: i64; // stack - 0xb0 | x9
  let mut v4: u8; // stack - 0x41
  let mut v5: [u8; 16]; // d0 | q0 | ram 0x1098b9bd0 | stack - 0x78 | stack - 0x80 | x21
  let mut v6: i64; // stack - 0x60 | x0 | x8
  let mut v7: *mut struct_12; // x0 | x23
  let mut v8: u64; // x20 | x22 | x24
  let mut v9: i64; // stack - 0xa8 | x0 | x23 | x9
  let mut v10: i64; // x1 | x22 | x24
  let mut v11: u64; // x1 | x22 | x24
  let mut v12: [u8; 16]; // x1:x0
  let mut v13: i64; // q0 | stack - 0x78 | stack - 0xa8 | x9
  let mut v14: [u8; 16]; // q1 | ram 0x1098b9be0 | stack - 0x70 | stack - 0xa0
  let mut v15: [u8; 16]; // q1 | ram 0x1098b9be0 | stack - 0x70
  let mut v16: i64; // stack - 0x58 | x1
  
  v1 = a1[1] as *mut ();
  v8 = a1[2];
  v7 = (*dat_1099fcff8)() as *mut struct_12;
  if (*v7).field_0x10 != 0x1 { // branch-flip
    v12 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v16 = SUB168(v12,8);
    v6 = SUB168(v12,0);
    (*v7).field_0x8 = v16;
    (*v7).field_0x10 = 1;
  }
  else {
    v6 = (*v7).field_0x0;
    v16 = (*v7).field_0x8;
  }
  (*v7).field_0x0 = v6 + 1;
  v5._0_16_ = dat_1098b9bd0;
  v15._0_16_ = dat_1098b9be0;
  if v8 != 0 {
    __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTRNtNtCshxvaOLs88l5_5alloc6string6StringuEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_uNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE0ECswNYa5su7Pa_12agent_skills(v5,v8,&mut v6,1);
    v9 = v1 as i64 + 0x28;
    v11 = v8;
    loop {
      __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapRNtNtCshxvaOLs88l5_5alloc6string6StringuNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE6insertCswNYa5su7Pa_12agent_skills(v5,v9);
      v9 += 0xb8;
      v11 -= 1;
      if !(v11 != 0) {
        break;
      }
    }
  }
  v3 = v5._0_8_ as i64;
  v13 = v5._8_8_;
  v14._0_16_ = v15._0_16_;
  v2._8_8_ = v16;
  v2._0_8_ = v6;
  __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCswNYa5su7Pa_12agent_skills5SkillE6retainNCNvBH_20merge_project_skillss_0EBH_(a0,&mut v3);
  v10 = *a1;
  v9 = a0[2];
  if v8 <= ((*a0 - v9) as u64) { // branch-flip
    if v8 != 0 {
      /* kuna: unstructured goto to label_10542e948 */ panic!("kuna: unstructured goto to label_10542e948");
    }
  }
  else {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECswNYa5su7Pa_12agent_skills(a0,v9,v8,8,0xb8);
    v9 = a0[2];
// label_10542e948:
    memcpy((a0[1] + v9 * 0xb8) as *mut (),v1,v8 * 0xb8);
  }
  a0[2] = v9 + v8;
  if v10 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,v10 * 0xb8,8);
  }
  v9 = a1[3];
  v1 = a1[4] as *mut ();
  v8 = a1[5];
  v10 = a0[5];
  if v8 <= ((a0[3] - v10) as u64) { // branch-flip
    if v8 == 0 {
      /* kuna: unstructured goto to label_10542e9c0 */ panic!("kuna: unstructured goto to label_10542e9c0");
    }
  }
  else {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECswNYa5su7Pa_12agent_skills(&mut a0[3],v10,v8,8,0x68);
    v10 = a0[5];
  }
  memcpy((a0[4] + v10 * 0x68) as *mut (),v1,v8 * 0x68);
// label_10542e9c0:
  v8 = v10 + v8;
  a0[5] = v8;
  if v9 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,v9 * 0x68,8);
  }
  v11 = a0[2];
  v5._0_8_ = &mut v4;
  if 2 <= v11 { // branch-flip
    if 0x15 <= v11 { // branch-flip
      __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainNtCswNYa5su7Pa_12agent_skills5SkillNCINvMNtCshxvaOLs88l5_5alloc5sliceSBZ_11sort_by_keyNtNtB1G_6string6StringNvB11_15skill_file_pathE0INtNtB1G_3vec3VecBZ_EEB11_(a0[1],v11,v5);
      v9 = a0[4];
    }
    else {
      __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtCswNYa5su7Pa_12agent_skills5SkillNCINvMNtCshxvaOLs88l5_5alloc5sliceSB1m_11sort_by_keyNtNtB23_6string6StringNvB1o_15skill_file_pathE0EB1o_(a0[1],v11,1,v5);
      v9 = a0[4];
    }
  }
  else {
    v9 = a0[4];
  }
  v5._0_8_ = &mut v4;
  if 2 <= v8 { // branch-flip
    if 0x15 <= v8 { // branch-flip
      __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainNtCswNYa5su7Pa_12agent_skills16SkillLoadFailureNCINvMNtCshxvaOLs88l5_5alloc5sliceSBZ_11sort_by_keyNtNtB1S_6string6StringNCNvB11_20merge_project_skillss0_0E0INtNtB1S_3vec3VecBZ_EEB11_(v9,v8,v5);
      v9 = v13;
      if v13 == 0 {
        return;
      }
    }
    else {
      __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtCswNYa5su7Pa_12agent_skills16SkillLoadFailureNCINvMNtCshxvaOLs88l5_5alloc5sliceSB1m_11sort_by_keyNtNtB2f_6string6StringNCNCNvNtB1o_13global_skills26scan_skills_from_directory0s3_0E0EB1o_(v9,v8,1,v5);
      v9 = v13;
      if v13 == 0 {
        return;
      }
    }
  }
  else {
    v9 = v13;
    if v13 == 0 {
      return;
    }
  }
  v10 = v9 * 9 + 0x11;
  if v10 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3 + v9 * -8 + -8,v10,8);
    return;
  }
  return;
}
