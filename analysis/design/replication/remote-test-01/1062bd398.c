// Generated c pseudocode; not original source.
// Address: 0x1062bd398; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
undefined16 __RNvXsf_NtCs3D23YHuNlAj_7deltadb6remoteNtB5_21TestDeltaRemoteClientNtB5_11DeltaRemote20fetch_history_deltas(unsigned long a0,unsigned long *a1,unsigned long *a2)
{
  char v1 [16]; // x1:x0
  unsigned long v2; // q0
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  *(unsigned long **)v1 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(200,8);
  if (*(unsigned long **)v1) {
    v2 = a2[1];
    **(unsigned long **)v1 = *a2;
    (*(unsigned long **)v1)[1] = v2;
    (*(unsigned long **)v1)[2] = a2[2];
    (*(unsigned long **)v1)[3] = a0;
    v2 = a1[1];
    (*(unsigned long **)v1)[4] = *a1;
    (*(unsigned long **)v1)[5] = v2;
    *(char *)&(*(unsigned long **)v1)[6] = 0;
    *(unsigned long *)&v1[8] = 0x10994c680;
    return *(unsigned __int128 *)v1;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,200); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
