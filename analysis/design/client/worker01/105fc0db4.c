// Generated c pseudocode; not original source.
// Address: 0x105fc0db4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvMs_NtCshe69um9x0vu_9scheduler8executorNtB5_18BackgroundExecutor15spawn_dedicatedNCNvNtCs3D23YHuNlAj_7deltadb7storage24spawn_transaction_workers_0NCB1m_0EB1q_(char *a0,unsigned long *a1,void *a2)
{
  unsigned long v1; // d0 | stack - 0x58
  long v2; // tmp_ldxn | x23 | x8
  void *v3; // x0 | x22
  unsigned long *v4; // x0
  long *v5; // x20
  unsigned long v6; // q0 | stack - 0x50
  unsigned long v7; // stack - 0x48 | x8
  
  v5 = (long *)*a1;
  v2 = *v5;
  *v5 = v2 + 1;
  if (0 <= v2) {
    v2 = a1[1];
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v3 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x140,8);
    if (v3) { // branch-flip
      memcpy(v3,a2,0x140);
      (**(void **)(v2 + 0x50))(&v1,v5,v3,0x10993fda8);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v4 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8);
      if (v4) {
        *v4 = v1;
        v4[1] = v6;
        v4[2] = v7;
        *a0 = 2;
        *(unsigned long **)&a0[8] = v4;
        return;
      }
    }
    else {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x140);
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18);
  }
  (*(void *)SoftwareBreakpoint(1,0x105fc0e8c))(); // jump-as-call
  return;
}
