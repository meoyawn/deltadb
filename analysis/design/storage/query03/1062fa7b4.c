// Generated c pseudocode; not original source.
// Address: 0x1062fa7b4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned long * __RNvMsl_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_12StorageState10alloc_root(long a0,char (*a1)[16])
{
  long v1; // x9
  bool v2; // tmp
  char v3 [16]; // q0 | stack - 0x50
  char *v4; // stack - 0x40
  long v5; // tmp_ldxn | x11 | x8
  unsigned long *v6; // x0 | x19
  long v7; // x0 | x11 | x8
  char v8 [16]; // q1
  void *v9; // stack - 0x38
  
  *(unsigned __int128 *)v3 = *(char (*)[16])((long)*a1 + 8);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v6 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x38,8);
  if (!v6)
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x38); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  *v6 = 1;
  v6[1] = 1;
  v6[2] = 0;
  v8 = a1[1];
  *(char (*)[16])&v6[3] = *a1;
  *(char (*)[16])&v6[5] = v8;
  while( true ) {
    v7 = v6[1];
    while (v7 != -1) {
      if (v7 < 0) {
        v4 = s_1099426f0;
        v9 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
        __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x109437e81,&v4,0x109942700);
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x38);
      }
      v1 = v7 + 1;
      v5 = v6[1];
      v2 = v5 == v7;
      v7 = v5;
      if (v2) {
        v6[1] = v1;
        v7 = __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtCsghpBqRFaYSg_4uuid4UuidNtNtNtCs3D23YHuNlAj_7deltadb7storage5state14WeakRootHandleINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertB1j_(a0 + 0x10,v3,v6);
        if ((unsigned long)(v7 - 1U) <= 0xfffffffffffffffd) {
          v5 = *(long *)(v7 + 8);
          *(long *)(v7 + 8) = v5 + -1;
          LORelease();
          if (v5 == 1) {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,0x38,8);
          }
        }
        return v6;
      }
    }
    InstructionSynchronizationBarrier();
  }
}
