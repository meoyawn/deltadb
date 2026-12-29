// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <worktree_mount::MountReplicaIdentity>::new
// Address: 0x102f2f798; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs4_Cs22YO9kUvf1T_14worktree_mountNtB5_20MountReplicaIdentity3new(char (*a0)[16],char (*a1)[16])
{
  long v1; // x1
  unsigned long v2; // x8
  long v3; // stack - 0x78 | x12
  long v4; // x20
  unsigned long v5; // q0
  unsigned long v6; // d1
  char v7 [16]; // q1
  unsigned long v8; // q1
  unsigned long v9; // d2
  unsigned long v10; // q2
  long v11; // stack - 0x70 | x9
  char (*v12)[16]; // stack - 0x68 | x13
  long *v13; // stack - 0x60
  char (*v14)[16]; // stack - 0x58 | x11
  long v15; // d0 | ram 0x1096816d0 | stack - 0x50 | x8
  long v16; // q0 | ram 0x1096816d8 | stack - 0x48 | x10
  unsigned long v17; // d1 | ram 0x1096816e0 | stack - 0x40
  unsigned long v18; // q1 | ram 0x1096816e8 | stack - 0x38
  unsigned long v19; // stack - 0x30 | x10
  unsigned long v20; // stack - 0x28
  
  v4 = *(long *)&a1[2][8];
  if (*(long *)(v4 + 0x10)) // branch-flip
    __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1096816f0);
  else {
    *(unsigned long *)(v4 + 0x10) = 0xffffffffffffffff;
    v11 = v4 + 0x18;
    v19 = *(unsigned long *)(v4 + 0x58);
    v14 = &a1[3];
    v3 = *(long *)*v14 + 0x10;
    v12 = &a1[2];
    v15 = dat_1096816d0;
    v16 = dat_1096816d8;
    v17 = dat_1096816e0;
    v18 = dat_1096816e8;
    v20 = 0;
    v7 = a1[1];
    *a0 = *a1;
    a0[1] = v7;
    v13 = (long *)&a1[2][8];
    __RNvMs4_NtCs3D23YHuNlAj_7deltadb6clientNtNtB7_15replica_context14ReplicaContext26finish_unsaved_delta_batch(&v3);
    if (((v15) && (v16)) && (v1 = v16 * 0x21 + 0x29, v1))
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15 + v16 * -0x20 + -0x20,v1,8);
    v2 = *(long *)(v4 + 0x10) + 1;
    *(unsigned long *)(v4 + 0x10) = v2;
    if (v2 <= 0x7ffffffffffffffe) {
      v9 = *(unsigned long *)(v4 + 0x460);
      v10 = *(unsigned long *)(v4 + 0x468);
      v5 = *(unsigned long *)(v4 + 0xb0);
      v6 = *(unsigned long *)(v4 + 0xb8);
      v8 = *(unsigned long *)(v4 + 0xc0);
      *(unsigned long *)a0[2] = *(unsigned long *)(v4 + 0xa8);
      *(unsigned long *)&a0[2][8] = v5;
      *(unsigned long *)a0[3] = v6;
      *(unsigned long *)&a0[3][8] = v8;
      *(unsigned long *)a0[4] = v9;
      *(unsigned long *)&a0[4][8] = v10;
      return;
    }
  }
  __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x109681c30); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
