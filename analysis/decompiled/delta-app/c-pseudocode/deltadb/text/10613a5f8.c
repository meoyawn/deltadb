// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::text::Text<deltadb::delta::DeltaId, deltadb::storage::StorageAllocator>>::apply_edit::<deltadb::storage::StorageAllocator>
// Address: 0x10613a5f8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RINvMs6_NtCs3D23YHuNlAj_7deltadb4textINtB6_4TextNtNtB8_5delta7DeltaIdNtNtB8_7storage16StorageAllocatorE10apply_editB15_EB8_(unsigned long *a0,long a1,char (*a2)[16],long *a3,long a4)
{
  unsigned long v1; // x25
  unsigned long v2; // x10 | x4
  unsigned long v3; // x1
  char *v4; // x26
  undefined8 v5; // stack - 0x108 | x23
  undefined8 v6; // stack - 0x100 | x24
  undefined8 v7; // stack - 0xc8 | x22
  char v8 [16]; // d0 | q0 | stack - 0x100 | stack - 0x108 | stack - 0x138 | stack - 0x140 | stack - 0x70 | stack - 0xd0 | w8 | x22 | x24 | x25 | x4 | x8
  char v9 [16]; // d0 | q0 | stack - 0x110 | stack - 0x140 | w8 | x1 | x23
  unsigned long *v10; // d0 | stack - 0x120 | stack - 0xb0 | stack - 0xe8 | x0 | x21
  long v11; // x23 | x26
  long v12; // q0 | stack - 0x118 | stack - 0xa8 | stack - 0xb8 | stack - 0xe0 | x24 | x3 | x9
  unsigned long v13; // x25 | x8
  unsigned long *v14; // x27
  char v15 [16]; // d1 | q0 | q1 | stack - 0x100 | stack - 0x130 | stack - 0x138 | x24
  long v16; // q1 | stack - 0x128 | stack - 0xf0
  unsigned long *v17; // d0 | stack - 0x120 | stack - 0xb0 | stack - 0xe8 | x21
  long v18; // q0 | stack - 0x118 | stack - 0xa8 | stack - 0xe0 | x3
  long v19; // d1 | stack - 0x130 | stack - 0xc0 | stack - 0xf8 | x8
  long v20; // q1 | stack - 0x128 | stack - 0xb8 | stack - 0xf0 | x24 | x3 | x8
  unsigned long *v21; // d0 | stack - 0x120 | stack - 0xb0 | stack - 0xe8 | x0 | x21
  long v22; // q0 | stack - 0x118 | stack - 0xa8 | stack - 0xb8 | stack - 0xe0 | x24 | x3
  unsigned long v23; // stack - 0x70 | x25
  
  if (a4) { // branch-flip
    __RINvYINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6cloned6ClonedINtNtNtBc_5slice4iter4IterTINtNtNtBc_3ops5range5RangejEjEEENtNtNtBa_6traits8iterator8Iterator7collectINtCsbBzRLphz2l6_8smallvec8SmallVecAB1n_j4_EECs3D23YHuNlAj_7deltadb(v8,*a3 + 0x10,*a3 + 0x10 + a3[1] * 0x18);
    v4 = (char *)*(unsigned long *)v8;
    if (v23 <= 4) {
      *(unsigned long *)&v8[8] = v23;
      v4 = v8;
    }
    __RINvNtNtCs3D23YHuNlAj_7deltadb14fragment_index9edit_plan10apply_editNtNtB6_5delta7DeltaIdNtNtB6_7storage16StorageAllocatorB1p_EB6_(v9,a1,a4,a2,v4,*(unsigned long *)&v8[8]);
    if (5 <= v23)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v8,v23 * 0x18,8);
    if (!(*(unsigned int *)v9 & 1)) {
      v19 = *(unsigned long *)&v15[8];
      v20 = v16;
      *(unsigned long *)&v8[8] = *(unsigned long *)v15;
      *(unsigned long *)v8 = *(unsigned long *)&v9[8];
      v11 = a3[3];
      v12 = v18;
      v10 = v17;
label_10613a784:
      v21 = v10;
      v22 = v12;
      __RNvNtCs3D23YHuNlAj_7deltadb4text23selected_insertion_text(v9,a3[2] + 0x10,v11,v10,v12);
      v7 = *(unsigned long *)&v8[8];
      if (v19) {
        v11 = v19 << 5;
        v5 = *(unsigned long *)&v9[8];
        v6 = *(unsigned long *)v15;
        v14 = (unsigned long *)(*(unsigned long *)&v8[8] + 0x10);
        v13 = 0;
        do {
          v12 = 0;
          if (v14[-2] <= v14[-1])
            v12 = v14[-1] - v14[-2];
          v3 = *v14;
          v2 = 0;
          if (v3 <= v14[1])
            v2 = v14[1] - v3;
          v1 = v2 + v13;
          if (((CARRY8(v2,v13)) || ((unsigned long)v6 < v1)) || ((v13 != v6 && (((v13 && (*(char *)(v5 + v13) <= '\xbf')) || ((v1 != v6 && (*(char *)(v5 + v1) <= '\xbf')))))))) {
            __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v5,v6,v13,v1,0x109947390);
            break;
          }
          v14 = &v14[4];
          __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtB7_7storage16StorageAllocatorE7replaceB7_(a1 + 0x118,v3,v12 + v3,v5 + v13,v2);
          v11 -= 0x20;
          v13 = v1;
        } while (v11);
      }
      *(char *)&a0[1] = 2;
      if ((*(unsigned long *)v9 != -1) && (*(unsigned long *)v9))
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v9[8],*(unsigned long *)v9,1);
      if (*(unsigned long *)v8)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,*(unsigned long *)v8 << 5,8);
      if (!v20)
        return;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v20 << 4,8);
      return;
    }
    *a0 = *(unsigned long *)&v9[8];
    a0[1] = *(unsigned long *)v15;
    a0[2] = *(unsigned long *)&v15[8];
    a0[3] = v16;
  }
  else {
    v12 = a3[1];
    v11 = *a3 + 0x10;
    *(unsigned __int128 *)v9 = *a2;
    *(unsigned __int128 *)v15 = a2[1];
    __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE20validate_linear_editB7_(v8,a1,v9,v11,v12);
    if (v8[8] == '\x02') {
      __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtB8_7storage16StorageAllocatorE4editINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6cloned6ClonedINtNtNtB2c_5slice4iter4IterTINtNtNtB2c_3ops5range5RangejEjEEEEB8_(a1,a2,v11,v11 + v12 * 0x18);
      v11 = a3[3];
      if (v11) { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v10 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8);
        if (!v10)
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        *v10 = 0;
        v10[1] = v11;
        v12 = 1;
      }
      else {
        v12 = 0;
        v10 = (unsigned long *)0x8;
      }
      __RNvMsa_NtCs3D23YHuNlAj_7deltadb4textNtB5_13EditTextDelta8to_patch(v8,a3);
      v20 = v12;
      goto label_10613a784;
    }
    *a0 = *(unsigned long *)v8;
    a0[1] = *(unsigned long *)&v8[8];
    a0[2] = v19;
    a0[3] = v20;
    v17 = v21;
    v18 = v22;
  }
  a0[4] = (unsigned long)v17;
  a0[5] = v18;
  return;
}
