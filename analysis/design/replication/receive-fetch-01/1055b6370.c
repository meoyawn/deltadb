// Generated c pseudocode; not original source.
// Address: 0x1055b6370; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNCNvXsm_NtCselsIFnXOfRf_12delta_remote6remoteNtB7_16CloudDeltaRemoteNtNtCs3D23YHuNlAj_7deltadb6remote11DeltaRemote20fetch_history_deltas0B9_(long *a0,char (*a1)[16],unsigned long a2)
{
  unsigned long *v1; // x0 | x21
  char (*v2)[16]; // x0
  char v3; // w8
  long v4; // x8
  unsigned long v5; // stack - 0x50 | x20 | x23 | x8
  char v6 [16]; // q0 | stack - 0x60
  unsigned long v7; // d0 | stack - 0x60
  unsigned long v8; // q0 | stack - 0x58
  
  if (a1[5][0]) { // branch-flip
    if (a1[5][0] == '\x03') {
      (**(void **)(*(long *)&a1[4][8] + 0x18))(a0,*(unsigned long *)a1[4]);
      v4 = *a0;
label_1055b6478:
      if (v4 != -2) { // branch-flip
        v5 = *(unsigned long *)a1[4];
        v1 = *(unsigned long **)&a1[4][8];
        if ((void *)*v1)
          (*(void *)*v1)(v5);
        if (v1[1])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v1[1],v1[2]);
        v5 = *(unsigned long *)a1[3];
        v1 = *(unsigned long **)&a1[3][8];
        if ((void *)*v1)
          (*(void *)*v1)(v5);
        if (v1[1])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v1[1],v1[2]);
        v3 = 1;
      }
      else {
        v3 = 3;
      }
      a1[5][0] = v3;
      return;
    }
  }
  else {
    v5 = *(unsigned long *)&a1[1][8];
    v6 = a1[2];
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v1 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x58,8);
    if (v1) { // branch-flip
      *v1 = 0;
      v1[2] = 0;
      v1[3] = 8;
      v1[4] = 0;
      v1[5] = 0;
      v1[6] = 0;
      v1[7] = 0x4000000;
      v1[8] = v5;
      v7 = SUB168(v6,0);
      v8 = SUB168(v6,8);
      v1[9] = v7;
      v1[10] = v8;
      *(unsigned long **)a1[3] = v1;
      *(unsigned long *)&a1[3][8] = 0x1098c52f8;
      v6 = *a1;
      v5 = *(unsigned long *)a1[1];
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v2 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x318,8);
      if (v2) {
        *v2 = v6;
        *(unsigned long *)v2[1] = v5;
        *(unsigned long **)&v2[1][8] = v1;
        v2[0x31][0] = 0;
        *(char (**)[16])a1[4] = v2;
        *(unsigned long *)&a1[4][8] = 0x1098c50c8;
        (*dat_1098c50e0)(a0,v2,a2);
        v4 = *a0;
        goto label_1055b6478;
      }
    }
    else {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x58);
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x318);
  }
  __RNvNtNtCs8Mbv00yxnRz_4core9panicking11panic_const28panic_const_async_fn_resumed(0x1098c4990); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
