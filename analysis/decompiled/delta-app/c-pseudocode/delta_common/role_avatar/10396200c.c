// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::role_avatar::LineAuthors>::new
// Address: 0x10396200c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs0_NtCs5yj3heXl1W2_12delta_common11role_avatarNtB5_11LineAuthors3new(unsigned long *a0,unsigned long *a1,unsigned long *a2,void *a3,unsigned long a4)
{
  void *v1; // x0 | x23
  unsigned long v2; // q0 | x8
  unsigned long v3; // d1 | q0
  unsigned long v4; // d1 | q1
  unsigned long v5; // d2 | q1
  unsigned long v6; // q2
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v1 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1420,8);
  if (v1) {
    memcpy(v1,a3,0x1420);
    v3 = *a1;
    v4 = a1[1];
    v2 = a1[3];
    a0[7] = a1[2];
    a0[8] = v2;
    v2 = a1[5];
    v5 = a1[6];
    v6 = a1[7];
    a0[9] = a1[4];
    a0[10] = v2;
    a0[0xb] = v5;
    a0[0xc] = v6;
    v2 = a1[8];
    a0[5] = v3;
    a0[6] = v4;
    v3 = a2[1];
    v4 = a2[2];
    v5 = a2[3];
    *a0 = *a2;
    a0[1] = v3;
    a0[2] = v4;
    a0[3] = v5;
    a0[4] = (unsigned long)v1;
    a0[0xd] = v2;
    a0[0xe] = 0;
    a0[0xf] = a4;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x1420); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
