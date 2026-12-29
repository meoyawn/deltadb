// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_runner::runner_auth::RunnerTokenProvider>::new
// Address: 0x10239cd74; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs0_NtCs9gzNNEMJy83_12delta_runner11runner_authNtB5_19RunnerTokenProvider3new(unsigned long *a0,unsigned long a1,unsigned long *a2)
{
  char (*v1)[16]; // x0 | x22
  char (*v2)[16]; // x0 | x23
  struct_57 *v3; // x0
  char v4 [16]; // d0 | q0
  char v5 [16]; // d0 | q0
  unsigned long v6; // q0
  unsigned long v7; // d1
  unsigned long v8; // q1
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v1 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x40,8);
  if (v1) { // branch-flip
    *(unsigned long *)&v4[8] = 1;
    *(unsigned long *)v4 = 1;
    *v1 = *(unsigned __int128 *)v4;
    v1[1] = dat_106fe71c0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v2 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x50,8);
    if (v2) {
      *(unsigned long *)&v5[8] = 1;
      *(unsigned long *)v5 = 1;
      *v2 = *(unsigned __int128 *)v5;
      *(unsigned long *)v2[1] = 0;
      *(unsigned long *)&v2[1][8] = 0;
      v2[2][0] = 0;
      *(unsigned long *)&v2[2][8] = 0;
      *(unsigned long *)v2[3] = 8;
      *(unsigned long *)v2[4] = 0;
      *(unsigned long *)&v2[4][8] = 0;
      *(unsigned long *)&v2[3][8] = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v3 = (struct_57 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8);
      if (v3) {
        v3->field_0x0 = 1;
        v3->field_0x8 = 1;
        v3->field_0x10 = 0;
        v6 = a2[1];
        v7 = a2[2];
        v8 = a2[3];
        *a0 = *a2;
        a0[1] = v6;
        a0[2] = v7;
        a0[3] = v8;
        v6 = a2[5];
        v7 = a2[6];
        v8 = a2[7];
        a0[4] = a2[4];
        a0[5] = v6;
        a0[6] = v7;
        a0[7] = v8;
        a0[8] = a1;
        a0[9] = (unsigned long)v1;
        a0[10] = (unsigned long)v2;
        a0[0xb] = (unsigned long)v3;
        return;
      }
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x40);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x50);
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18);
}
