// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::replica_context::ReplicaContext>::worktree_snapshot_at_version
// Address: 0x106287c1c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs4_NtCs3D23YHuNlAj_7deltadb6clientNtNtB7_15replica_context14ReplicaContext28worktree_snapshot_at_version(void *a0,unsigned long *a1,char (*a2)[16])
{
  long v1; // x8
  long v2; // tmp_ldxn | x10
  unsigned long *v3; // x0 | x9
  unsigned long v4; // d0 | stack - 0x30 | x8
  long *v5; // x10
  unsigned long v6; // q0 | x20
  char v7 [16]; // q0 | stack - 0x60
  unsigned long v8; // d0 | d1 | q1 | stack - 0x80
  char v9 [16]; // q1 | stack - 0x50
  unsigned long v10; // q0 | q1 | stack - 0x78
  unsigned long v11; // d1 | d2 | stack - 0x70
  char v12 [16]; // q2 | stack - 0x40
  unsigned long v13; // q1 | q2 | stack - 0x68
  unsigned long v14; // d0 | stack - 0x60
  unsigned long v15; // q0 | stack - 0x58
  unsigned long v16; // d1 | stack - 0x50
  unsigned long v17; // q1 | stack - 0x48
  unsigned long v18; // d0 | stack - 0x40
  unsigned long v19; // q0 | stack - 0x38
  
  v1 = ((long *)a0)[1];
  v3 = ((unsigned long **)a0)[2];
  v5 = (long *)*v3;
  v2 = *v5;
  *v5 = v2 + 1;
  if (0 <= v2) {
    v6 = *v3;
    v7 = *(char (*)[16])(v1 + 0x448);
    v8 = *(unsigned long *)(v1 + 0x90);
    v10 = *(unsigned long *)(v1 + 0x98);
    v11 = *(unsigned long *)(v1 + 0xa0);
    v13 = *(unsigned long *)(v1 + 0xa8);
    v9 = *a2;
    v12 = a2[1];
    v4 = *(unsigned long *)a2[2];
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v3 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xaa0,8);
    if (v3) {
      v14 = SUB168(v7,0);
      v15 = SUB168(v7,8);
      v16 = SUB168(v9,0);
      v17 = SUB168(v9,8);
      *v3 = v14;
      v3[1] = v15;
      v3[2] = v16;
      v3[3] = v17;
      v18 = SUB168(v12,0);
      v19 = SUB168(v12,8);
      v3[4] = v18;
      v3[5] = v19;
      v3[6] = v4;
      v3[7] = v6;
      v3[8] = v8;
      v3[9] = v10;
      v3[10] = v11;
      v3[0xb] = v13;
      v8 = a1[1];
      v4 = a1[2];
      v6 = a1[3];
      v3[0xc] = *a1;
      v3[0xd] = v8;
      v3[0xe] = v4;
      v3[0xf] = v6;
      *(unsigned short *)((long)v3 + 0x81) = 0;
      return;
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xaa0);
  }
  (*(void *)SoftwareBreakpoint(1,0x106287cd4))(); // jump-as-call
  return;
}
