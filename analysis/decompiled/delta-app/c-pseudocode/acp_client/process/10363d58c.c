// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <acp_client::process::StderrLines>::push
// Address: 0x10363d58c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs3_NtCslNuI3ivjBNK_10acp_client7processNtB5_11StderrLines4push(unsigned long *a0,char *a1,long a2) // return-dupe x2
{
  char v1; // w26
  long v2; // x1
  unsigned long v3; // stack - 0x78 | stack - 0xa0 | x22 | x23 | x24
  unsigned int v4; // stack - 0x80 | w8
  unsigned long v5; // stack - 0xa8 | x22 | x8
  unsigned int *v6; // stack - 0x90 | x8
  unsigned long v7; // x2
  char *v8; // x19
  char *v9; // x1 | x19
  unsigned long v10; // stack - 0x68 | stack - 0xa8 | x22 | x8
  unsigned long v11; // x23
  unsigned long v12; // stack - 0xa0 | x24
  unsigned long v13; // stack - 0x98
  void *v14; // stack - 0x88
  unsigned int v15; // stack - 0x7c
  unsigned long v16; // stack - 0x78 | x22
  unsigned char v17; // stack - 0x70 | w9
  undefined7 v18; // stack - 0x6f
  unsigned long v19; // stack - 0x68 | x22
  
  if (!a2)
    return;
  v10 = a0[2];
  v9 = a1;
  while( true ) {
    while( true ) {
      v8 = &v9[1];
      v1 = *v9;
      v9 = v8;
      if (v1 != '\n') break;
      if ((v10) && (*(char *)(a0[1] + v10 + -1) == '\r')) {
        v10 -= 1;
        a0[2] = v10;
      }
      __RNvMNtCshxvaOLs88l5_5alloc6stringNtB2_6String15from_utf8_lossy(&v4,a0[1],v10);
      v3 = v16;
      __RNvMs_NtCslNuI3ivjBNK_10acp_client14connection_logNtB4_13ConnectionLog13record_stderr(&a0[3],v16,CONCAT71(v18,v17));
      if (1 <= CONCAT44(v15,v4))
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,CONCAT44(v15,v4),1);
      v10 = 0;
      a0[2] = 0;
      if (v8 == &a1[a2])
        return;
    }
    if (v10 != 0x10000) { // branch-flip
label_10363d780:
      if (v10 == *a0) goto label_10363d78c;
    }
    else {
      v5 = a0[1];
      v12 = 0x10000;
      __RNvXs2_NtNtCs8Mbv00yxnRz_4core3str5lossyNtB5_10Utf8ChunksNtNtNtNtB9_4iter6traits8iterator8Iterator4next(&v4,&v5);
      if (CONCAT44(v15,v4)) { // branch-flip
        do {
          v10 = v19;
          v3 = CONCAT71(v18,v17);
          __RNvXs2_NtNtCs8Mbv00yxnRz_4core3str5lossyNtB5_10Utf8ChunksNtNtNtNtB9_4iter6traits8iterator8Iterator4next(&v4,&v5);
        } while (CONCAT44(v15,v4));
        __RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(&v4,v3,v10);
        if (!(v4 & (v17 ^ 1)))
          v10 = 0;
        v7 = a0[2];
        v11 = v7 - v10;
        if (v7 < v10) {
          __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(0,v11,v7,0x1096f1f28);
          __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(0,v11); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
      }
      else {
        v11 = a0[2];
      }
      __RNvMNtCshxvaOLs88l5_5alloc6stringNtB2_6String15from_utf8_lossy(&v4,a0[1],v11);
      v6 = &v4;
      v14 = __RNvXsb_NtCshxvaOLs88l5_5alloc6borrowINtB5_3CoweENtNtCs8Mbv00yxnRz_4core3fmt7Display3fmtCslNuI3ivjBNK_10acp_client;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v5,0x1093b064d,&v6);
      v2 = CONCAT44(v15,v4);
      if ((v2 != -1) && (v2))
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,v2,1);
      v3 = v12;
      v10 = v5;
      __RNvMs_NtCslNuI3ivjBNK_10acp_client14connection_logNtB4_13ConnectionLog13record_stderr(&a0[3],v12,v13);
      if (v10)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v10,1);
      v7 = a0[2];
      v10 = v7 - v11;
      if (v7 < v11)
        __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(0,v11);
      a0[2] = 0;
      if (v11) { // branch-flip
        if (v7 == v11) {
label_10363d77c:
          v10 = 0;
          goto label_10363d780;
        }
        memmove((void *)a0[1],(void *)((long)(void *)a0[1] + v11),v10);
      }
      else if (!v7) goto label_10363d77c;
      a0[2] = v10;
      if (v10 == *a0) {
label_10363d78c:
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVechE8grow_oneB7_(a0);
      }
    }
    *(char *)(a0[1] + v10) = v1;
    v10 += 1;
    a0[2] = v10;
    if (v8 == &a1[a2])
      return;
  }
}
