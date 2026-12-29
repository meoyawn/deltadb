// Generated c pseudocode; not original source.
// Address: 0x105c4ad20; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE3newB7_(char (*a0)[16],unsigned long *a1)
{
  char v1 [16]; // q0 | q1 | ram 0x106fe71f0 | stack - 0xd0
  char v2 [16]; // q0 | stack - 0xc0
  unsigned long v3 [2]; // stack - 0x98
  char (*v4)[16]; // x0 | x20
  char (*v5)[16]; // x0
  unsigned long *v6; // x0
  char v7 [16]; // d0 | q0
  char v8 [16]; // d1 | q1
  char v9 [16]; // d1 | q1
  char v10 [16]; // d1 | q1
  char v11 [16]; // d1 | q1
  unsigned long v12; // d0 | stack - 0xd0
  unsigned long v13; // q0 | stack - 0xc8
  char v14 [16]; // q1 | stack - 0xb0
  unsigned long v15; // stack - 0xa0 | x8
  unsigned long v16; // stack - 0x88
  unsigned long v17; // d0 | stack - 0x80
  unsigned long v18; // q0 | stack - 0x78
  char v19 [16]; // q1 | stack - 0x70
  char v20; // stack - 0x60
  char v21 [16]; // q0 | stack - 0x48 | stack - 0x58
  char v22 [16]; // q0 | stack - 0x48 | stack - 0x58
  unsigned long v23; // stack - 0x38
  
  __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB11_5delta7DeltaIdENtNtB7_9allocator12ArcAllocatorE25with_parent_tracking_kindB11_(v2,1);
  v17 = *a1;
  v18 = a1[1];
  *(unsigned __int128 *)v19 = *(char (*)[16])&a1[2];
  v20 = 1;
  v16 = 0;
  v3[0] = 1;
  *(unsigned __int128 *)v21 = ZEXT816(0);
  v23 = 0;
  memcpy(&v22,&v21,0x10);
  __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB11_5delta7DeltaIdENtNtB7_9allocator12ArcAllocatorE9push_withB11_(v2,v3,1);
  *a0 = *(unsigned __int128 *)v2;
  a0[1] = *(unsigned __int128 *)v14;
  *(unsigned long *)a0[2] = v15;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v4 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xc30,8);
  v1 = dat_106fe71f0;
  if (v4) { // branch-flip
    *(unsigned long *)&v7[8] = 1;
    *(unsigned long *)v7 = 1;
    *v4 = *(unsigned __int128 *)v7;
    v4[1] = dat_106fe71f0;
    *(unsigned int *)v4[2] = 0;
    *(unsigned int *)&v4[0x62][8] = 0;
    *(char (**)[16])&a0[2][8] = v4;
    *(unsigned long *)a0[3] = 0;
    *(unsigned long *)&a0[4][8] = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v4 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2130,8);
    if (!v4) goto label_105c4af00;
    *(unsigned long *)&v8[8] = 1;
    *(unsigned long *)v8 = 1;
    *v4 = *(unsigned __int128 *)v8;
    v4[1] = v1;
    *(unsigned int *)v4[2] = 0;
    *(unsigned int *)&v4[0x122][8] = 0;
    *(char (**)[16])a0[5] = v4;
    *(unsigned long *)&a0[5][8] = 0;
    *(unsigned long *)a0[7] = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v4 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2630,8);
    if (!v4) {
label_105c4aee8:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x2630);
      goto label_105c4aef4;
    }
    *(unsigned long *)&v9[8] = 1;
    *(unsigned long *)v9 = 1;
    *v4 = *(unsigned __int128 *)v9;
    v4[1] = v1;
    *(unsigned int *)v4[2] = 0;
    *(unsigned int *)&v4[0x132][8] = 0;
    *(char (**)[16])&a0[7][8] = v4;
    *(unsigned long *)a0[8] = 0;
    *(unsigned long *)&a0[9][8] = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v4 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2630,8);
    if (!v4) goto label_105c4aee8;
    *(unsigned long *)&v10[8] = 1;
    *(unsigned long *)v10 = 1;
    *v4 = *(unsigned __int128 *)v10;
    v4[1] = v1;
    *(unsigned int *)v4[2] = 0;
    *(unsigned int *)&v4[0x132][8] = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v5 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x830,8);
    if (v5) {
      *(unsigned long *)&v11[8] = 1;
      *(unsigned long *)v11 = 1;
      *v5 = *(unsigned __int128 *)v11;
      v5[1] = v1;
      *(unsigned int *)v5[2] = 0;
      *(unsigned int *)&v5[0x42][8] = 0;
      *(char (**)[16])a0[10] = v5;
      *(unsigned long *)&a0[10][8] = 0;
      *(unsigned long *)a0[0xc] = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v6 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xa30,8);
      if (v6) {
        v12 = SUB168(v1,0);
        v13 = SUB168(v1,8);
        *v6 = 1;
        v6[1] = 1;
        v6[2] = v12;
        v6[3] = v13;
        *(unsigned int *)&v6[4] = 0;
        *(unsigned int *)&v6[0xa5] = 0;
        *(unsigned long **)a0[0xf] = v6;
        *(unsigned long *)&a0[0xf][8] = 0;
        *(unsigned long *)a0[0x11] = 0;
        *(char (**)[16])&a0[0xc][8] = v4;
        *(unsigned long *)a0[0xd] = 0;
        *(unsigned long *)&a0[0xe][8] = 0;
        return;
      }
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xa30); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
  }
  else {
label_105c4aef4:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xc30);
label_105c4af00:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x2130);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x830);
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xa30);
}
