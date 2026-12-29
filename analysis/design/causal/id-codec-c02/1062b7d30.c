// Generated c pseudocode; not original source.
// Address: 0x1062b7d30; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXs5_NtCs3D23YHuNlAj_7deltadb5deltaNtB5_9ActorUuidNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt(unsigned long *a0,unsigned long a1)
{
  unsigned long v1; // stack - 0x60 | x21
  char v2 [24]; // stack - 0x48
  unsigned long v3; // x2
  unsigned long v4; // stack - 0x58 | x20
  unsigned long v5; // stack - 0x60 | x21
  unsigned long v6; // stack - 0x58 | x20
  
  v5 = (*a0 & 0xff00ff00ff00ff00) >> 8 | (*a0 & 0xff00ff00ff00ff) << 8;
  v5 = (v5 & 0xffff0000ffff0000) >> 0x10 | (v5 & 0xffff0000ffff) << 0x10;
  v4 = v5 >> 0x20 | v5 << 0x20;
  v5 = (a0[1] & 0xff00ff00ff00ff00) >> 8 | (a0[1] & 0xff00ff00ff00ff) << 8;
  v5 = (v5 & 0xffff0000ffff0000) >> 0x10 | (v5 & 0xffff0000ffff) << 0x10;
  v5 = v5 >> 0x20 | v5 << 0x20;
  if (v4 || CARRY8(v4 - 1,(unsigned long)(1000 <= v5))) {
    __RNvMsa_NtCs8Mbv00yxnRz_4core3fmtNtB5_9Formatter11debug_tuple(v2,a1,"actorParentSnapshotCutIdDirSymlinkMaybeDone polled after value takenTryMaybeDone polled after value taken",5);
    v3 = 0x10994c240;
  }
  else {
    __RNvMsa_NtCs8Mbv00yxnRz_4core3fmtNtB5_9Formatter11debug_tuple(v2,a1,"actorParentSnapshotCutIdDirSymlinkMaybeDone polled after value takenTryMaybeDone polled after value taken",5);
    v3 = 0x10994bfc0;
    a0 = &v1;
    v1 = v5;
    v6 = v4;
  }
  __RNvMs2_NtNtCs8Mbv00yxnRz_4core3fmt8buildersNtB5_10DebugTuple6finish(__RNvMs2_NtNtCs8Mbv00yxnRz_4core3fmt8buildersNtB5_10DebugTuple5field(v2,a0,v3));
  return;
}
