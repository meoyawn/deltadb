// Generated c pseudocode; not original source.
// Address: 0x106343ca8; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
undefined16 __RNvYNCINvMNtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB8_19PersistenceRegistry13register_typeNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesEs0_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTRShEE9call_onceBc_(unsigned long a0,unsigned long a1)
{
  char v1 [16]; // q0 | stack - 0x60 | stack - 0x68 | stack - 0x70
  long *v2; // stack - 0x78 | x20
  long v3; // stack - 0x80 | x23 | x8
  long *v4; // stack - 0x78 | x0 | x1 | x19 | x22
  unsigned long v5; // stack - 0x70 | x0 | x21
  char v6 [16]; // x1:x0
  long *v7; // stack - 0x78 | x19 | x20
  unsigned long v8; // stack - 0x70 | x21
  unsigned long v9; // stack - 0x68 | x8
  unsigned long v10; // stack - 0x50 | stack - 0x68 | x8
  
  __RNvNtNtCsgM0rPfGsOym_8lz4_flex5block15decompress_safe25decompress_size_prepended(&v3,a0,a1);
  if (v3 != 1) { // branch-flip
    v5 = v8;
    v2 = v7;
    __RNvYNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtCscrEF41KkH36_9versioned9Versioned21deserialize_versionedCs3D23YHuNlAj_7deltadb(&v3,v8,v9);
    if (v3) {
      *(unsigned long *)&v1[8] = v9;
      *(unsigned long *)v1 = v8;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v4 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,8);
      if (!v4)
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x20); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      *v4 = v3;
      v4[1] = (long)v7;
      *(char (*)[16])&v4[2] = *(unsigned __int128 *)v1;
      if (v2)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v2,1);
      v5 = 0;
      *(unsigned long *)&v6[8] = (unsigned long)v4; // return-dupe
      *(unsigned long *)v6 = v5;
      return *(unsigned __int128 *)v6;
    }
    v4 = v7;
    if (v2)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v2,1);
  }
  else {
    v10 = v9;
    v4 = (long *)__RNCNCINvMNtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB7_19PersistenceRegistry13register_typeINtNtBb_7history15HistorySnapshotNtB9_16StorageAllocatorNtB1w_19DurableWorktreeFileEEs0_00Bb_(v1);
  }
  v5 = 1;
  *(unsigned long *)&v6[8] = (unsigned long)v4;
  *(unsigned long *)v6 = v5;
  return *(unsigned __int128 *)v6;
}
