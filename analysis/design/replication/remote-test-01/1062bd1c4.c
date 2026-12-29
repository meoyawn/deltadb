// Generated c pseudocode; not original source.
// Address: 0x1062bd1c4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
undefined16 __RNvXsf_NtCs3D23YHuNlAj_7deltadb6remoteNtB5_21TestDeltaRemoteClientNtB5_11DeltaRemote19fetch_history_since(unsigned long a0,unsigned long *a1,unsigned long *a2,unsigned long *a3)
{
  char v1 [16]; // x1:x0
  unsigned long v2; // q0
  unsigned long v3; // d1
  unsigned long v4; // q1
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  *(unsigned long **)v1 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xf0,8);
  if (*(unsigned long **)v1) {
    v2 = a2[1];
    v3 = a2[2];
    v4 = a2[3];
    **(unsigned long **)v1 = *a2;
    (*(unsigned long **)v1)[1] = v2;
    (*(unsigned long **)v1)[2] = v3;
    (*(unsigned long **)v1)[3] = v4;
    v2 = a1[1];
    (*(unsigned long **)v1)[5] = *a1;
    (*(unsigned long **)v1)[6] = v2;
    v2 = a3[1];
    v3 = a3[2];
    v4 = a3[3];
    (*(unsigned long **)v1)[7] = *a3;
    (*(unsigned long **)v1)[8] = v2;
    (*(unsigned long **)v1)[4] = a0;
    (*(unsigned long **)v1)[9] = v3;
    (*(unsigned long **)v1)[10] = v4;
    (*(unsigned long **)v1)[0xb] = a3[4];
    *(char *)&(*(unsigned long **)v1)[0xc] = 0;
    *(unsigned long *)&v1[8] = 0x10994c620;
    return *(unsigned __int128 *)v1;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xf0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
