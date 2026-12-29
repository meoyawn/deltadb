// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::presence::actor_groups_with_unresolved_collaborators
// Address: 0x1029e6020; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs8IpwkmZUuEM_11thread_view8presence42actor_groups_with_unresolved_collaborators(struct_113 *a0,long *a1,struct_114 *a2,unsigned long a3)
{
  long v1; // d0 | stack - 0x70 | stack - 0xd0 | x9
  long *v2; // stack - 0xa8 | x10 | x24 | x8
  char v3 [16]; // d0 | q0 | ram 0x109652698 | stack - 0x70 | x22
  char v4; // stack - 0x41
  long *v5; // stack - 0xa8 | x24 | x8
  long v6; // q0 | x1 | x21
  long *v7; // x22 | x8
  long *v8; // x22
  unsigned long v9; // stack - 0x60 | x23
  long v10; // d0 | q0
  long v11; // q0 | stack - 0x68 | stack - 0xc8 | x9
  char v12 [16]; // q1 | stack - 0x60 | stack - 0xc0
  long *v13; // stack - 0xa0 | x11 | x8
  long *v14; // stack - 0x98 | x10
  long v15; // stack - 0x90 | x9
  long v16; // stack - 0x88 | x12
  unsigned long v17; // stack - 0x80 | x2 | x22
  char *v18; // sp | stack - 0x78 | x8
  char v19 [16]; // q1 | ram 0x1096526a8 | stack - 0x60 | x23 | x8
  
  v5 = (long *)a1[1];
  v6 = a1[2];
  v13 = &v5[v6 * 3];
  memcpy(&v3,&dat_109652698,0x10);
  memcpy(&v19,&dat_1096526a8,0x10);
  v14 = NULL;
  v16 = 0;
  v2 = v5;
  __RINvXs_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters6copiedINtB5_6CopiedINtNtB7_7flatten7FlattenINtNtNtBb_5slice4iter4IterINtCsbBzRLphz2l6_8smallvec8SmallVecANtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidj1_EEEENtNtNtB9_6traits8iterator8Iterator4folduNCINvNtB7_3map8map_foldB2q_TB2q_uEuNCINvXs8_NtCs3fRkGY2FHAU_9hashbrown3setINtB4z_7HashSetB2q_INtNtBb_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEINtNtB3h_7collect6ExtendB2q_E6extendBP_E0NCINvNvB3d_8for_each4callB4i_NCINvXs1i_NtB4B_3mapINtB7J_7HashMapB2q_uB5m_EIB6s_B4i_E6extendINtB3W_3MapBP_B4q_EE0E0E0ECs8IpwkmZUuEM_11thread_view(&v2,v3);
  v1 = *(unsigned long *)v3;
  v11 = *(unsigned long *)&v3[8];
  memcpy(&v12,&v19,0x10);
  v2 = a2->field_0x0;
  v15 = (long)v2 + a2->field_0x8 + 1;
  v14 = &v2[1];
  v10 = *v2;
  v13 = (unsigned long)(CONCAT17(-(0 <= v10),CONCAT16(-('\0' <= (char)((unsigned long)v10 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v10 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v10 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v10 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v10 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v10 >> 8)),-('\0' <= (char)v10)))))))) & 0x8080808080808080);
  v16 = a2->field_0x18;
  v17 = a3;
  v18 = &v1;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6filter6FilterINtNtB2h_6copied6CopiedINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set4IterB11_EENCNvNtCs8IpwkmZUuEM_11thread_view8presence42actor_groups_with_unresolved_collaborators0EE9from_iterB4x_(v3,&v2);
  v7 = (long *)*(unsigned long *)&v3[8];
  v9 = *(unsigned long *)v19;
  if (2 <= (unsigned long)*(unsigned long *)v19) {
    if (0x15 <= (unsigned long)*(unsigned long *)v19) // branch-flip
      __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort8unstable7ipnsortNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidNvYBT_NtNtB8_3cmp10PartialOrd2ltECsd3o7nXBhynO_6thread(*(unsigned long *)&v3[8],*(unsigned long *)v19,&v4);
    else {
      __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidNvYB1m_NtNtBa_3cmp10PartialOrd2ltECs8IpwkmZUuEM_11thread_view(*(unsigned long *)&v3[8],*(unsigned long *)v19,1,&v4);
    }
  }
  if (v9 <= (unsigned long)(*a1 - v6)) { // branch-flip
    if (!v9) goto label_1029e6110;
  }
  else {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8IpwkmZUuEM_11thread_view(a1,v6,v9,8,0x18);
    v5 = (long *)a1[1];
    v6 = a1[2];
  }
  v10 = v6 * 3;
  v6 += v9;
  v5 = &v5[v10 + 2];
  do {
    v8 = &v7[2];
    v10 = v7[1];
    v5[-2] = *v7;
    v5[-1] = v10;
    v7 = &v5[3];
    *v5 = 1;
    v9 -= 1;
    v5 = v7;
    v7 = v8;
  } while (v9);
label_1029e6110:
  a1[2] = v6;
  a0->field_0x10 = v6;
  v6 = a1[1];
  a0->field_0x0 = *a1;
  a0->field_0x8 = v6;
  *&a0->field_0x18 = *(unsigned __int128 *)v3;
  a0->field_0x28 = *(unsigned long *)v19;
  if ((v11) && (v6 = v11 * 0x11 + 0x19, v6))
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1 + v11 * -0x10 + -0x10,v6,8);
  return;
}
