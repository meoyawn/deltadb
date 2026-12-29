// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: worktree_mount::inspect_mount_actor
// Address: 0x102f2d330; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCs22YO9kUvf1T_14worktree_mount19inspect_mount_actor(char (*a0)[16],struct_135 *a1) // return-dupe
{
  long *v1; // stack - 0x78 | x19 | x21
  char v2 [16]; // q0 | stack - 0x60 | stack - 0x68
  unsigned long *v3; // stack - 0x80 | x19 | x8
  unsigned long v4; // stack - 0x68
  unsigned long *v5; // stack - 0x50 | x8
  long *v6; // stack - 0x78 | x19 | x21 | x8
  char v7; // stack - 0x31
  long v8; // tmp_ldxn | x10 | x8 | x9
  unsigned long v9; // tmp_ldxn | x12 | x8 | x9
  unsigned long *v10; // stack - 0x80 | x0 | x19
  unsigned long v11; // stack - 0x70 | x10 | x9
  unsigned long v12; // stack - 0x60
  unsigned long v13; // stack - 0x58 | x8
  unsigned long v14; // stack - 0x48
  unsigned long v15; // stack - 0x40
  
  if (!a1) {
label_102f2d3b8:
    *(unsigned long *)*a0 = 0x8000000000000000;
    return;
  }
  if (!(a1->field_0x0 & 1)) {
    *(unsigned long *)*a0 = 0x8000000000000001;
    return;
  }
  v10 = a1->field_0x10;
  if ((v10 == (unsigned long *)0xffffffffffffffff) || (v9 = *v10, !v9)) goto label_102f2d3b8;
  *v10 = v9 + 1;
  if (0xffffffffffffffff <= v9) {
    (*(void *)SoftwareBreakpoint(1,0x102f2d548))(); // jump-as-call, return-dupe
    return;
  }
  v3 = v10;
  if (__RNvMsk_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_13WorktreeMount10is_stopped(&v10[2]) & 1) { // branch-flip
    *(unsigned long *)*a0 = 0x8000000000000006;
    v9 = *v10 - 1;
    *v10 = v9;
  }
  else {
    v8 = *(long *)v10[0x1a];
    *(long *)v10[0x1a] = v8 + 1;
    if (v8 < 0) {
      (*(void *)SoftwareBreakpoint(1,0x102f2d548))();
      return;
    }
    v1 = (long *)v10[0x1a];
    v11 = v10[0x1b];
    v9 = v1[2];
    v6 = v1;
    if (0xfffffffffffffff0 <= v9 || v9 & 8) { // branch-flip
label_102f2d420:
      __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock16lock_shared_slow(&v1[2],0);
    }
    else {
      if (v1[2] != v9) goto label_102f2d420;
      v1[2] = v9 + 0x10;
    }
    v9 = v1[3];
    v11 = v1[0x10];
    v8 = v9 - 0x10;
    if (v9 <= 0xf)
      v8 = 3;
    if (2 <= v8) { // branch-flip
      if (v8 != 2) { // branch-flip
        v4 = 0;
        v12 = 1;
        v15 = 0x60000020;
        v5 = &v4;
        v13 = 0;
        v14 = 0x10967fd68;
        if (__RNvXs2a_NtCs3D23YHuNlAj_7deltadb8worktreeNtB6_10MountErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&v1[3],&v5))
          __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("a Display implementation returned an error unexpectedlyErrorMountNamespacedirectory_nameAbsPathBufMountRecordKey",0x37,&v7,0x10967f9d0,0x10967fd98); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        *(unsigned long *)&v2[8] = v12;
        *(unsigned long *)v2 = v4;
        *a0 = *(unsigned __int128 *)v2;
        *(unsigned long *)a0[1] = v13;
      }
      else {
        *(unsigned long *)*a0 = 0x8000000000000004;
      }
    }
    else if (v8) // branch-flip
      *(unsigned long *)*a0 = 0x8000000000000003;
    else {
      *(unsigned long *)*a0 = 0x8000000000000002;
    }
    v10 = (unsigned long *)&v1[2];
    v9 = *v10;
    *v10 = v9 - 0x10;
    LORelease();
    if ((v9 & 0xfffffffffffffff2) != 0x12) { // branch-flip
      v8 = *v6;
      *v6 = v8 + -1;
      LORelease();
    }
    else {
      __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock18unlock_shared_slow(v10);
      v8 = *v6;
      *v6 = v8 + -1;
      LORelease();
    }
    if (v8 != 1) {
      v9 = *v3;
      *v3 = v9 - 1;
      if (v9 - 1)
        return;
      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeMountE9drop_slowBH_(&v3); // return-dupe
      return;
    }
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api6rwlock6RwLockNtNtCs4pkbhdAeDpO_11parking_lot10raw_rwlock9RawRwLockINtCs5msrwDcjMdD_5watch5StateNtNtCs3D23YHuNlAj_7deltadb8worktree11MountStatusEEE9drop_slowB2K_(&v6);
    v9 = *v3 - 1;
    *v3 = v9;
  }
  if (v9)
    return;
  __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeMountE9drop_slowBH_(&v3);
  return;
}
