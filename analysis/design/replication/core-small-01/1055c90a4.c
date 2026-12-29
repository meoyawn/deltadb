// Generated c pseudocode; not original source.
// Address: 0x1055c90a4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsk_NtCselsIFnXOfRf_12delta_remote6remoteNtB5_27HistoryReplicationPackCache4take(unsigned long *a0,void *a1,unsigned long a2)
{
  long v1; // x22 | x25
  unsigned long v2; // x10 | x20
  long v3; // stack - 0xc0 | x23
  unsigned long v4; // x8
  unsigned long v5; // x20 | x28 | x8 | x9
  unsigned long v6; // x11 | x2 | x25 | x26
  unsigned long v7; // x20
  unsigned long v8; // x21 | x4
  long v9; // x22 | x25 | x26 | x3
  long v10; // stack - 0xc0 | x23 | x27
  long *v11; // x27
  unsigned long v12; // x28
  char v13 [16]; // q0 | stack - 0x90 | stack - 0xb8
  char v14 [16]; // q1 | stack - 0x80 | stack - 0xa8
  long v15; // stack - 0x70 | stack - 0x98 | x8
  char v16 [16]; // q0 | stack - 0x90
  char v17 [16]; // q1 | stack - 0x80
  long v18; // stack - 0x70 | x8
  
  v12 = ((unsigned long *)a1)[5];
  if (v12) {
    v8 = 0;
    v1 = ((long *)a1)[3];
    v7 = ((unsigned long *)a1)[2];
    v5 = 0;
    if (v7 <= ((unsigned long *)a1)[4])
      v5 = v7;
    v5 = ((unsigned long *)a1)[4] - v5;
    v4 = v7 - v5;
    v6 = (v12 - v4) * 0x30;
    v2 = v7;
    if (v12 < v4 || !(v12 - v4)) {
      v6 = 0;
      v2 = v5 + v12;
    }
    if (v5 != v2) {
      v8 = 0;
      v9 = v1 + v5 * 0x30;
      v5 = v12;
      if (v4 <= v12)
        v5 = v4;
      v10 = v5 * 0x30;
      do {
        if (__RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdNtBQ_17HistoryDeltaBatchINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_ECselsIFnXOfRf_12delta_remote(v9,a2) & 1) goto label_1055c9184;
        v9 += 0x30;
        v8 += 1;
        v10 -= 0x30;
      } while (v10);
    }
    if (v6) {
      v9 = v1;
      do {
        if (__RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdNtBQ_17HistoryDeltaBatchINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_ECselsIFnXOfRf_12delta_remote(v9,a2) & 1) {
label_1055c9184:
          if (v12 <= v8) // branch-flip
            __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(0x109115ac1,0x14,0x1098c4f20);
          else {
            v6 = ((long *)a1)[4];
            v5 = 0;
            if (v7 <= v6 + v8)
              v5 = v7;
            v9 = (v6 + v8) - v5;
            v11 = (long *)(v1 + v9 * 0x30);
            __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdNtBQ_17HistoryDeltaBatchINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6removeBO_ECselsIFnXOfRf_12delta_remote(a0,v11,a2);
            if (v11[3])
              return;
            v10 = *v11;
            *(unsigned __int128 *)v16 = *(char (*)[16])&v11[1];
            *(unsigned __int128 *)v17 = *(char (*)[16])&v11[3];
            v18 = v11[5];
            if (v8 <= v12 + ~v8) { // branch-flip
              v5 = 0;
              if (v7 <= v6 + 1U)
                v5 = v7;
              v9 = (v6 + 1U) - v5;
              ((long *)a1)[4] = v9;
            }
            else {
              v5 = 0;
              if (v7 <= v9 + 1U)
                v5 = v7;
              v6 = (v9 + 1U) - v5;
              v8 = v12 + ~v8;
            }
            __RNvMs1_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeNtNtCselsIFnXOfRf_12delta_remote6remote28CachedHistoryReplicationPackE9wrap_copyB19_(v7,v1,v6,v9,v8);
            ((long *)a1)[5] = v12 - 1;
            if (v10) {
              memcpy(&v13,&v16,0x10);
              memcpy(&v14,&v17,0x10);
              v15 = v18;
              ((long *)a1)[6] = ((long *)a1)[6] - v18;
              v3 = v10;
              __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdNtBR_17HistoryDeltaBatchEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCselsIFnXOfRf_12delta_remote(&v3);
              return;
            }
          }
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1098c4f38); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        v9 += 0x30;
        v8 += 1;
        v6 -= 0x30;
      } while (v6);
    }
  }
  *a0 = 0xffffffffffffffff;
  return;
}
