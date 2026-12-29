// Generated c pseudocode; not original source.
// Address: 0x1055c8da0; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsk_NtCselsIFnXOfRf_12delta_remote6remoteNtB5_27HistoryReplicationPackCache11retain_pack(void *a0,unsigned long *a1)
{
  unsigned long v1; // x10 | x12 | x21 | x9
  unsigned long v2; // x11 | x21 | x24 | x8
  unsigned long v3; // x10 | x21
  unsigned long v4; // x21 | x26 | x9
  long v5; // stack - 0xc0 | x27 | x9
  unsigned long v6; // x27 | x4 | x8
  long *v7; // x10 | x8
  unsigned long *v8; // x8
  unsigned long v9; // x9
  long *v10; // x10
  unsigned long v11; // x11
  long v12; // x11 | x3
  long v13; // x13 | x2 | x8
  unsigned long v14; // x21
  long v15; // x23
  unsigned long v16; // x24 | x8
  unsigned long v17; // x25
  long v18; // stack - 0xc0 | x27
  unsigned long v19; // d0
  unsigned long v20; // q0
  unsigned long v21; // q1
  unsigned long v22; // d2
  unsigned long v23; // q2
  char v24 [16]; // q0 | stack - 0x90 | stack - 0xb8
  char v25 [16]; // q0 | q1 | stack - 0x80 | stack - 0xa8
  long v26; // stack - 0x70 | stack - 0x98 | x8 | x9
  char v27 [16]; // q0 | stack - 0x90
  char v28 [16]; // q1 | stack - 0x80
  long v29; // stack - 0x70 | x8
  
  if (!a1[3]) {
    __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdNtBR_17HistoryDeltaBatchEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCselsIFnXOfRf_12delta_remote(a1); // tail-call, return-dupe
    return;
  }
  v17 = a1[5];
  v4 = ((unsigned long *)a0)[7] - v17;
  if (((unsigned long *)a0)[7] < v17) {
    __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdNtBR_17HistoryDeltaBatchEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCselsIFnXOfRf_12delta_remote(a1);
    return;
  }
  v14 = *(unsigned long *)((long)a0 + 0x10);
  v16 = ((unsigned long *)a0)[5];
  if (v16) { // branch-flip
    v6 = 0;
    v15 = ((long *)a0)[3];
    v3 = ((unsigned long *)a0)[4];
    v1 = 0;
    if (v14 <= v3)
      v1 = v14;
    v9 = v3 - v1;
    v11 = v14 - v9;
    v13 = (v16 - v11) * 0x30;
    v2 = v14;
    if (v16 < v11 || !(v16 - v11)) {
      v13 = 0;
      v2 = v9 + v16;
    }
    if (v9 != v2) {
      v6 = 0;
      v2 = v16;
      if (v11 <= v16)
        v2 = v11;
      v12 = v2 * 0x30;
      v7 = (long *)(v3 * 0x30 + v1 * -0x30 + v15 + 0x20);
      do {
        v10 = &v7[6];
        if (*v7 == a1[4]) goto label_1055c8ed4;
        v6 += 1;
        v12 -= 0x30;
        v7 = v10;
      } while (v12);
    }
    if (v13) {
      v7 = (long *)(v15 + 0x20);
      do {
        v10 = &v7[6];
        if (*v7 == a1[4]) goto label_1055c8ed4;
        v6 += 1;
        v13 -= 0x30;
        v7 = v10;
      } while (v13);
    }
  }
  else {
    v15 = ((long *)a0)[3];
  }
  v6 = ((unsigned long *)a0)[6];
  if (v6 <= v4 && v16 <= 0xf) goto label_1055c9018;
  goto label_1055c8fb4;
label_1055c8ed4:
  if (v16 <= v6)
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1098c4ef0); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  v13 = ((long *)a0)[4];
  v1 = 0;
  if (v14 <= v13 + v6)
    v1 = v14;
  v12 = (v13 + v6) - v1;
  v7 = (long *)(v15 + v12 * 0x30);
  v18 = *v7;
  *(unsigned __int128 *)v27 = *(char (*)[16])&v7[1];
  *(unsigned __int128 *)v28 = *(char (*)[16])&v7[3];
  v29 = v7[5];
  if (v6 <= v16 + ~v6) { // branch-flip
    v1 = 0;
    if (v14 <= v13 + 1U)
      v1 = v14;
    v12 = (v13 + 1U) - v1;
    ((long *)a0)[4] = v12;
  }
  else {
    v1 = 0;
    if (v14 <= v12 + 1U)
      v1 = v14;
    v13 = (v12 + 1U) - v1;
    v6 = v16 + ~v6;
  }
  __RNvMs1_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeNtNtCselsIFnXOfRf_12delta_remote6remote28CachedHistoryReplicationPackE9wrap_copyB19_(v14,v15,v13,v12,v6);
  v16 -= 1;
  ((unsigned long *)a0)[5] = v16;
  if (!v18) {
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1098c4ef0);
  }
  memcpy(&v24,&v27,0x10);
  memcpy(&v25,&v28,0x10);
  v26 = v29;
  ((long *)a0)[6] = ((long *)a0)[6] - v29;
  v5 = v18;
  __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdNtBR_17HistoryDeltaBatchEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCselsIFnXOfRf_12delta_remote(&v5);
  v6 = ((unsigned long *)a0)[6];
  if (v6 <= v4 && v16 <= 0xf) goto label_1055c9018;
label_1055c8fb4:
  do {
    if (!v16) {
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1098c4f08); // return-dupe
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1098c4ef0);
    }
    v13 = ((long *)a0)[4];
    v1 = v13 + 1;
    v3 = 0;
    if (v14 <= v1)
      v3 = v14;
    v16 -= 1;
    ((long *)a0)[4] = v1 - v3;
    ((unsigned long *)a0)[5] = v16;
    v7 = (long *)(v15 + v13 * 0x30);
    if (!*v7) {
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1098c4f08);
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1098c4ef0);
    }
    v26 = v7[5];
    *(unsigned __int128 *)v24 = *(char (*)[16])&v7[1];
    *(unsigned __int128 *)v25 = *(char (*)[16])&v7[3];
    v6 -= v26;
    v5 = *v7;
    __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdNtBR_17HistoryDeltaBatchEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCselsIFnXOfRf_12delta_remote(&v5);
  } while (v4 < v6 || 0xf < v16);
label_1055c9018:
  ((long *)a0)[6] = v6 + v17;
  if (v16 == v14) {
    __RNvMs3_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeNtNtCselsIFnXOfRf_12delta_remote6remote28CachedHistoryReplicationPackE4growB19_((unsigned long *)((long)a0 + 0x10));
    v16 = ((unsigned long *)a0)[5];
    v14 = ((unsigned long *)a0)[2];
    v15 = ((long *)a0)[3];
  }
  ((long *)a0)[5] = v16 + 1;
  v16 = ((long *)a0)[4] + v16;
  v4 = 0;
  if (v14 <= v16)
    v4 = v14;
  v8 = (unsigned long *)(v15 + (v16 - v4) * 0x30);
  v19 = *a1;
  v20 = a1[1];
  v21 = a1[3];
  v22 = a1[4];
  v23 = a1[5];
  v8[2] = a1[2];
  v8[3] = v21;
  v8[4] = v22;
  v8[5] = v23;
  *v8 = v19;
  v8[1] = v20;
  return;
}
