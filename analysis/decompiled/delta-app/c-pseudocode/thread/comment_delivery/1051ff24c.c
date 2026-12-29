// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread::comment_delivery::CommentRouting>::is_pending
// Address: 0x1051ff24c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

bool __RNvMNtCsd3o7nXBhynO_6thread16comment_deliveryNtB2_14CommentRouting10is_pending(void *a0,unsigned long a1,void *a2) // return-dupe
{
  long *v1; // tmp
  unsigned long v2; // x11 | x9
  unsigned int v3; // w9
  long *v4; // tmp
  unsigned int v5; // s0 | w11
  long v6; // stack - 0x1f0 | x8
  char v7 [440]; // stack - 0x1d8
  unsigned int v8; // w8
  long *v9; // x0 | x10
  long v10; // x0 | x10 | x11
  long v11; // x11
  char v12; // h0
  char v13; // s0
  char v14; // s0
  unsigned long v15; // stack - 0x1e8 | x1
  unsigned long v16; // stack - 0x1e0 | x2
  
  v8 = 0;
  v3 = ((unsigned int *)a2)[0x11d] ^ ((unsigned int)(((int *)a2)[0x11c] * 0x27220a95) >> 0x1b | ((int *)a2)[0x11c] * -0x1bbead60);
  v3 = ((unsigned int *)a2)[0x11e] ^ (v3 * 0x27220a95 >> 0x1b | v3 * -0x1bbead60);
  v10 = ((long *)a0)[2];
  while (!v10) {
    v5 = 1 << (unsigned long)((((unsigned int *)a2)[0x11f] ^ (v3 * 0x27220a95 >> 0x1b | v3 * -0x1bbead60)) * 0x27220a95 >> (unsigned long)(v8 & 0x1f) & 0x1f);
    if (!(((unsigned int *)a0)[0x48] & v5)) goto label_1051ff37c;
    v5 = ((unsigned int *)a0)[0x48] & v5 - 1;
    v12 = POPCOUNT((char)(v5 >> 8));
    v13 = POPCOUNT((char)(v5 >> 0x10));
    v14 = POPCOUNT((char)(v5 >> 0x18));
    a0 = *(void **)((long)a0 + (unsigned long)((unsigned int)CONCAT13(v14,CONCAT12(v13,CONCAT11(v12,POPCOUNT((char)v5)))) & 0xffffff00 | (unsigned int)(POPCOUNT((char)v5) + v12 + v13 + v14) & 0xff) * 8 + 0x20);
    v8 += 5;
    v10 = ((long *)a0)[2];
  }
  if (v10 != 1) { // branch-flip
    v10 = ((long *)a0)[4];
    v11 = ((long *)a0)[5] * 0x98;
    while (v11) {
      v9 = (long *)(v10 + 0x80);
      v1 = (long *)(v10 + 0x88);
      v10 += 0x98;
      v11 -= 0x98;
      if (*v1 == ((long *)a2)[0x8f] && *v9 == ((long *)a2)[0x8e])
        return 0;
    }
  }
  else {
    v2 = ((unsigned long *)a0)[4];
    v9 = (long *)*(long *)((long)a0 + 0x18);
    if (((unsigned long *)a0)[0x4f] <= 4) {
      v2 = ((unsigned long *)a0)[0x4f];
      v9 = (long *)((long)a0 + 0x18);
    }
    v10 = v2 * 0x98;
    while (v10) {
      v1 = &((long *)v9)[0x10];
      v4 = &((long *)v9)[0x11];
      v9 = &((long *)v9)[0x13];
      v10 -= 0x98;
      if (*v4 == ((long *)a2)[0x8f] && *v1 == ((long *)a2)[0x8e])
        return 0;
    }
  }
label_1051ff37c:
  __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot20resolve_anchor_range(&v6,a1,(long)a2 + 0x370);
  if (v6 != 1)
    return 0;
  __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot15chunks_in_range(v7,a1,v15,v16,0x1098a9888);
  do {
    v10 = __RNvXsc_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_15RopeSliceChunksNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4nextCsd3o7nXBhynO_6thread(v7);
    if (!v10)
      return 0;
  } while (!SUB168(__RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECsd3o7nXBhynO_6thread(),8));
  return v10 != 0;
}
