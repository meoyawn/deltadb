// Generated c pseudocode; not original source.
// Address: 0x105c4af24; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE5emptyB7_(void *a0)
{
  char v1 [16]; // q0 | q1 | ram 0x106fe71f0 | stack - 0x30
  char (*v2)[16]; // x0 | x20
  char (*v3)[16]; // x0
  unsigned long *v4; // x0
  char v5 [16]; // d0 | q0
  char v6 [16]; // d1 | q1
  char v7 [16]; // d1 | q1
  char v8 [16]; // d1 | q1
  char v9 [16]; // d1 | q1
  unsigned long v10; // d0 | stack - 0x30
  unsigned long v11; // q0 | stack - 0x28
  
  __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB11_5delta7DeltaIdENtNtB7_9allocator12ArcAllocatorE25with_parent_tracking_kindB11_(1);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v2 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xc30,8);
  v1 = dat_106fe71f0;
  if (v2) { // branch-flip
    *(unsigned long *)&v5[8] = 1;
    *(unsigned long *)v5 = 1;
    *v2 = *(unsigned __int128 *)v5;
    v2[1] = dat_106fe71f0;
    *(unsigned int *)v2[2] = 0;
    *(unsigned int *)&v2[0x62][8] = 0;
    ((char (**)[16])a0)[5] = v2;
    ((unsigned long *)a0)[6] = 0;
    ((unsigned long *)a0)[9] = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v2 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2130,8);
    if (!v2) goto label_105c4b0ac;
    *(unsigned long *)&v6[8] = 1;
    *(unsigned long *)v6 = 1;
    *v2 = *(unsigned __int128 *)v6;
    v2[1] = v1;
    *(unsigned int *)v2[2] = 0;
    *(unsigned int *)&v2[0x122][8] = 0;
    ((char (**)[16])a0)[10] = v2;
    ((unsigned long *)a0)[0xb] = 0;
    ((unsigned long *)a0)[0xe] = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v2 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2630,8);
    if (!v2) {
label_105c4b094:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x2630);
      goto label_105c4b0a0;
    }
    *(unsigned long *)&v7[8] = 1;
    *(unsigned long *)v7 = 1;
    *v2 = *(unsigned __int128 *)v7;
    v2[1] = v1;
    *(unsigned int *)v2[2] = 0;
    *(unsigned int *)&v2[0x132][8] = 0;
    ((char (**)[16])a0)[0xf] = v2;
    ((unsigned long *)a0)[0x10] = 0;
    ((unsigned long *)a0)[0x13] = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v2 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2630,8);
    if (!v2) goto label_105c4b094;
    *(unsigned long *)&v8[8] = 1;
    *(unsigned long *)v8 = 1;
    *v2 = *(unsigned __int128 *)v8;
    v2[1] = v1;
    *(unsigned int *)v2[2] = 0;
    *(unsigned int *)&v2[0x132][8] = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v3 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x830,8);
    if (v3) {
      *(unsigned long *)&v9[8] = 1;
      *(unsigned long *)v9 = 1;
      *v3 = *(unsigned __int128 *)v9;
      v3[1] = v1;
      *(unsigned int *)v3[2] = 0;
      *(unsigned int *)&v3[0x42][8] = 0;
      ((char (**)[16])a0)[0x14] = v3;
      ((unsigned long *)a0)[0x15] = 0;
      ((unsigned long *)a0)[0x18] = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v4 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xa30,8);
      if (v4) {
        v10 = SUB168(v1,0);
        v11 = SUB168(v1,8);
        *v4 = 1;
        v4[1] = 1;
        v4[2] = v10;
        v4[3] = v11;
        *(unsigned int *)&v4[4] = 0;
        *(unsigned int *)&v4[0xa5] = 0;
        ((unsigned long **)a0)[0x1e] = v4;
        ((unsigned long *)a0)[0x1f] = 0;
        ((unsigned long *)a0)[0x22] = 0;
        ((char (**)[16])a0)[0x19] = v2;
        ((unsigned long *)a0)[0x1a] = 0;
        ((unsigned long *)a0)[0x1d] = 0;
        return;
      }
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xa30); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
  }
  else {
label_105c4b0a0:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xc30);
label_105c4b0ac:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x2130);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x830);
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xa30);
}
