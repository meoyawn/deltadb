// Generated c pseudocode; not original source.
// Address: 0x10629d6b0; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsp_NtCs3D23YHuNlAj_7deltadb5deltaNtB5_5Clock7reserve(char (*a0)[16],long *a1,long a2)
{
  char *v1; // x0
  long v2; // x1
  char (*v3)[16]; // x8
  long v4; // x10
  long v5; // x19 | x20
  long v6; // x19 | x20
  char (*v7)[16]; // x20
  char v8; // wzr
  char v9 [16]; // q1
  
  if (a2) { // branch-flip
    v5 = *a1;
    v6 = v5;
    if (!*(char *)(v5 + 0x10)) {
      *(char *)(v5 + 0x10) = '\x01';
      goto label_10629d6e4;
    }
  }
  else {
    __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt("reserving delta ids requires a countpush_rejectedcheckpoint_would_orphan_local_deltas://commitactorParentSnapshotCutIdDirSymlinkMaybeDone polled after value takenTryMaybeDone polled after value taken",0x49,0x10994bee8);
    a2 = v2;
    a0 = v3;
  }
  __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(v5 + 0x10,a2,0xffffffff);
label_10629d6e4:
  v7 = (char (*)[16])(v6 + 0x18);
  v4 = *(long *)*v7;
  v9 = *(char (*)[16])(v6 + 0x28);
  *a0 = *v7;
  a0[1] = v9;
  *(long *)*v7 = v4 + 1;
  a2 -= 1;
  if (a2) {
    v4 += 2;
    do {
      v9 = *(char (*)[16])(v6 + 0x28);
      *a0 = *v7;
      a0[1] = v9;
      *(long *)*v7 = v4;
      v4 += 1;
      a2 -= 1;
    } while (a2);
  }
  v1 = (char *)(v5 + 0x10);
  if (*v1 != '\x01') {
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v1,0); // tail-call
    return;
  }
  *v1 = v8;
  return;
}
