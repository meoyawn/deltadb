// Generated c pseudocode; not original source.
// Address: 0x106287e50; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMs4_NtCs3D23YHuNlAj_7deltadb6clientNtNtB7_15replica_context14ReplicaContext34stamp_serialized_version_if_needed(long *a0,unsigned long a1)
{
  long v1; // x10
  char v2; // w22
  long v3; // x12 | x9
  bool v4; // tmp
  unsigned long v5; // stack - 0x68 | x11 | x26 | x9
  long *v6; // x19 | x2
  unsigned int v7; // w24
  char v8 [16]; // q0 | stack - 0x80 | stack - 0xd8
  unsigned long v9; // stack - 0x110
  unsigned long v10; // stack - 0x68 | x11 | x26 | x8 | x9
  void *v11; // stack - 0x88 | x0 | x23
  unsigned long v12; // stack - 0x80
  void *v13; // x0 | x23
  unsigned long *v14; // x0
  long v15; // x0
  long *v16; // x0 | x1 | x19
  unsigned long v17; // x1
  long v18; // x12 | x9
  long v19; // tmp_ldxn | x20 | x8
  char *v20; // x21
  char v21; // w22
  void *v22; // x10 | x22 | x8
  unsigned long *v23; // x27
  char v24; // wzr
  unsigned long *v25; // stack - 0x108 | x0
  unsigned long v26; // stack - 0x100
  unsigned long v27; // d0 | stack - 0xb0 | stack - 0xf8
  unsigned long v28; // q0 | stack - 0xa8 | stack - 0xf0
  unsigned long v29; // d1 | stack - 0xa0 | stack - 0xe8
  unsigned long v30; // q1 | stack - 0x98 | stack - 0xe0
  char v31 [16]; // q1 | stack - 0x78 | stack - 0xc8
  unsigned long v32; // stack - 0x68 | stack - 0xb8 | x8
  char v33 [16]; // d0 | q0 | stack - 0xb0
  char v34 [16]; // d1 | q1 | stack - 0xa0
  char v35 [16]; // q1 | stack - 0x78
  
  v7 = *(unsigned int *)(a0[1] + 0x4a0);
  if (v7 <= *(unsigned int *)(a0[1] + 0x290))
    return;
  v19 = *(long *)(*(long *)a0[2] + 0x538);
  v20 = (char *)(v19 + 0x10);
  v22 = (void *)0x1;
  v21 = '\x01';
  if (!*v20) {
    *v20 = '\x01';
    v16 = a0;
    goto label_106287eac;
  }
  while( true ) {
    v21 = (char)v22;
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(v19 + 0x10,a1,0xffffffff);
    v16 = a0;
label_106287eac:
    *(unsigned __int128 *)v33 = *(char (*)[16])(v19 + 0x18);
    *(unsigned __int128 *)v34 = *(char (*)[16])(v19 + 0x28);
    *(long *)(v19 + 0x18) = *(long *)(v19 + 0x18) + 1;
    v2 = *v20;
    if (v2 == v21)
      *v20 = v24;
    if (v2 != '\x01')
      __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v19 + 0x10,0);
    v19 = v16[1];
    v5 = *(unsigned long *)(v19 + 0x270);
    v22 = *(void **)(v19 + 0x268);
    if (*(unsigned long *)(v19 + 0x288) <= 1) {
      v5 = *(unsigned long *)(v19 + 0x288);
      v22 = (void *)(v19 + 0x268);
    }
    v20 = (char *)(v5 << 5);
    if (2 <= v5) { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v13 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v20,8);
      if (!v13)
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v20); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      v23 = &v12;
      memcpy(v13,v22,(unsigned long)v20);
      v11 = v13;
      v10 = v5;
    }
    else {
      v23 = &v10;
      memcpy(&v11,v22,(unsigned long)v20);
    }
    *v23 = v5;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v14 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x110,8);
    a0 = v16;
    if (v14) {
      v27 = *(unsigned long *)v33;
      v28 = *(unsigned long *)&v33[8];
      v29 = *(unsigned long *)v34;
      v30 = *(unsigned long *)&v34[8];
      *(unsigned long *)&v8[8] = v12;
      *(unsigned long *)v8 = (unsigned long)v11;
      *v14 = 0x800000000000000c;
      *(unsigned int *)&v14[1] = v7;
      memcpy(&v31,&v35,0x10);
      v32 = v10;
      v9 = 1;
      v25 = v14;
      a0 = &v16[5];
      v6 = NULL;
      if (*a0)
        v6 = a0;
      v26 = 1;
      __RNvMsf_NtCs3D23YHuNlAj_7deltadb6clientNtB5_8Timeline12record_delta(v19,&v9,v6);
      v15 = v16[3];
      v16 = *(long **)(v16[1] + 0x498);
      if (!v16) {
        __RNvMsf_NtCs3D23YHuNlAj_7deltadb6clientNtB5_8Timeline9wake_sync(v15,v16); // return-dupe
        return;
      }
      v18 = v16[5];
      while (v18 != 0x3fffffffffffffff) {
        v1 = v18 + 1;
        v3 = v16[5];
        v4 = v3 == v18;
        v18 = v3;
        if (v4) {
          v16[5] = v1;
          v19 = *v16;
          *v16 = v19 + 1;
          if (v19 < 0) {
            (*(void *)SoftwareBreakpoint(1,0x10628806c))(v15); // jump-as-call
            return;
          }
          __RNvMsf_NtCs3D23YHuNlAj_7deltadb6clientNtB5_8Timeline9wake_sync(v15,v16);
          return;
        }
      }
      __RNvNtCs8Mbv00yxnRz_4core9panicking5panic("cannot clone `Sender` -- too many outstanding senders",0x35,0x109947180);
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x110);
    a1 = v17;
  }
}
