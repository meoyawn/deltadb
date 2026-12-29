// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_ipc::ownership_path
// Address: 0x101f1ce48; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCslVgUnQAawMN_9delta_ipc14ownership_path(unsigned long *a0,void *a1,unsigned long a2)
{
  unsigned long v1; // d0 | stack - 0x48 | stack - 0x58 | x1 | x20
  void *v2; // stack - 0x50 | x0 | x22
  unsigned long v3; // x23
  void *v4; // q0 | stack - 0x50 | x0 | x22 | x9
  unsigned long v5; // stack - 0x48 | stack - 0x58 | x1 | x20 | x8
  
  if (0 <= (long)a2) {
    if (a2) { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v3 = 1;
      v2 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a2,1);
      if (!v2) {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v3,a2); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      memcpy(v2,a1,a2);
    }
    else {
      v2 = (void *)0x1;
    }
    v1 = a2;
    v4 = v2;
    v5 = a2;
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECslVgUnQAawMN_9delta_ipc(&v1,a2);
    *(unsigned int *)((long)v4 + v5) = 0x636f6c2e;
    *(char *)&((unsigned int *)((long)v4 + v5))[1] = 0x6b;
    *a0 = v1;
    a0[1] = (unsigned long)v4;
    a0[2] = v5 + 5;
    return;
  }
  v3 = 0;
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v3,a2);
}
