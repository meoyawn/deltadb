// Generated c pseudocode; not original source.
// Address: 0x105d6830c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned long __RNvMsD_NtCs3D23YHuNlAj_7deltadb7historyNtB5_13StoredHistory27complete_checkpoint_packing(long a0,void *a1)
{
  unsigned long v1; // stack - 0x58 | x10 | x11 | x25
  unsigned long *v2; // x8 | x9
  unsigned long v3; // stack - 0x58 | x10 | x11 | x25 | x8
  void *v4; // d0 | stack - 0x78 | x0 | x23
  unsigned long v5; // q0 | stack - 0x70
  unsigned long v6; // x0 | x24
  void *v7; // x0 | x23
  long v8; // x0 | x19
  unsigned long v9; // x21
  unsigned long *v10; // x26
  unsigned long v11; // d1 | stack - 0x68
  unsigned long v12; // q1 | stack - 0x60
  
  v6 = __RNvMsD_NtCs3D23YHuNlAj_7deltadb7historyNtB5_13StoredHistory26checkpoint_packing_matches();
  if ((int)v6) {
    v1 = ((unsigned long *)a1)[10];
    v2 = *(void **)(unsigned long *)((long)a1 + 0x48);
    if (((unsigned long *)a1)[0xd] <= 1) {
      v1 = ((unsigned long *)a1)[0xd];
      v2 = (unsigned long *)((long)a1 + 0x48);
    }
    v9 = v1 << 5;
    if (2 <= v1) { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v7 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v9,8);
      if (!v7) {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v9); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v10 = &v5;
      memcpy(v7,v2,v9);
      v4 = v7;
      v3 = v1;
    }
    else {
      v10 = &v3;
      memcpy(&v4,v2,v9);
    }
    *v10 = v1;
    v8 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtBS_7history20LocalCheckpointStateINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE7get_mutBO_EBS_(a0 + 0x250,a1);
    if (!v8) {
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1099398b8);
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v9);
    }
    if ((*(long *)(v8 + 0x30)) && (2 <= *(unsigned long *)(v8 + 0x58)))
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)(v8 + 0x38),*(unsigned long *)(v8 + 0x58) << 5,8);
    *(unsigned long *)(v8 + 0x30) = 1;
    *(void **)(v8 + 0x38) = v4;
    *(unsigned long *)(v8 + 0x40) = v5;
    *(unsigned long *)(v8 + 0x48) = v11;
    *(unsigned long *)(v8 + 0x50) = v12;
    *(unsigned long *)(v8 + 0x58) = v3;
  }
  return v6;
}
