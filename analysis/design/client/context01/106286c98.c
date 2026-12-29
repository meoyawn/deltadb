// Generated c pseudocode; not original source.
// Address: 0x106286c98; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMs4_NtCs3D23YHuNlAj_7deltadb6clientNtNtB7_15replica_context14ReplicaContext15history_version(unsigned long *a0,void *a1)
{
  unsigned long v1; // x10 | x23 | x8
  void *v2; // x11 | x9
  void *v3; // x0 | x22
  long v4; // x8
  unsigned long v5; // x20
  
  v4 = ((long *)a1)[1];
  v1 = *(unsigned long *)(v4 + 0x270);
  v2 = *(void **)(v4 + 0x268);
  if (*(unsigned long *)(v4 + 0x288) <= 1) {
    v1 = *(unsigned long *)(v4 + 0x288);
    v2 = (void *)(v4 + 0x268);
  }
  v5 = v1 << 5;
  if (2 <= v1) {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v3 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v5,8);
    if (!v3)
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v5); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    memcpy(v3,v2,v5);
    a0[4] = v1;
    *a0 = (unsigned long)v3;
    a0[1] = v1;
    return;
  }
  memcpy(a0,v2,v5);
  a0[4] = v1;
  return;
}
