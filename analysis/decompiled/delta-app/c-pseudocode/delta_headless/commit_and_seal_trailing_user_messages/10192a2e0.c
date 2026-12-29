// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_headless::commit_and_seal_trailing_user_messages
// Address: 0x10192a2e0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCsltTK35yF6pL_14delta_headless38commit_and_seal_trailing_user_messages(char (*a0)[16],unsigned long a1,void *a2,unsigned long a3) // return-dupe x3
{
  char v1 [16]; // q0 | stack - 0x6d8 | stack - 0x6e0
  long v2; // stack - 0x6d8 | x23
  unsigned long v3; // stack - 0x6d0 | x22
  long v4; // stack - 0x6e0 | x8
  char v5 [1104]; // stack - 0x6c8
  unsigned long v6; // stack - 0x177 | stack - 0x268 | stack - 0x278 | w8 | w9 | x2 | x20
  char v7; // stack - 0x178 | stack - 0x278 | w8
  char v8 [21]; // stack - 0x75
  void *v9; // stack - 0x270 | x0 | x25 | x9
  unsigned long v10; // x0 | x26
  long v11; // x27
  long v12; // stack - 0x6d8 | x23
  long v13; // stack - 0x6d0 | x22 | x8
  void *v14; // stack - 0x270 | x0 | x25 | x9
  unsigned long v15; // d0 | stack - 0x268 | stack - 0x278 | x2 | x20
  unsigned long v16; // q0 | stack - 0x260
  unsigned long v17; // d1 | stack - 0x258
  unsigned long v18; // q1 | stack - 0x250
  char v19 [16]; // q1 | stack - 0x248
  char v20 [16]; // q0 | stack - 0x238
  unsigned long v21; // d0 | stack - 0x228
  unsigned long v22; // q0 | stack - 0x220
  unsigned long v23; // d1 | stack - 0x218
  unsigned long v24; // q1 | stack - 0x210
  unsigned long v25; // d1 | stack - 0x208
  unsigned long v26; // q1 | stack - 0x200
  unsigned long v27; // d0 | stack - 0x1f8
  unsigned long v28; // q0 | stack - 0x1f0
  unsigned long v29; // d0 | stack - 0x1e8
  unsigned long v30; // q0 | stack - 0x1e0
  unsigned long v31; // d1 | stack - 0x1d8
  unsigned long v32; // q1 | stack - 0x1d0
  unsigned long v33; // d1 | stack - 0x1c8
  unsigned long v34; // q1 | stack - 0x1c0
  unsigned long v35; // d0 | stack - 0x1b8
  unsigned long v36; // q0 | stack - 0x1b0
  unsigned long v37; // d0 | stack - 0x1a8
  unsigned long v38; // q0 | stack - 0x1a0
  unsigned long v39; // d1 | stack - 0x198
  unsigned long v40; // q1 | stack - 0x190
  unsigned long v41; // d0 | stack - 0x188
  unsigned long v42; // q0 | stack - 0x180
  unsigned int v43; // stack - 0x177 | stack - 0x277 | w9
  undefined3 v44; // stack - 0x173
  long v45; // stack - 0x170
  unsigned long v46; // d0 | stack - 0x168 | stack - 0x268
  unsigned long v47; // q0 | stack - 0x160 | stack - 0x260
  unsigned long v48; // d1 | stack - 0x158 | stack - 0x258
  unsigned long v49; // q1 | stack - 0x150 | stack - 0x250
  char v50 [16]; // q1 | stack - 0x148 | stack - 0x248
  char v51 [16]; // q0 | stack - 0x138 | stack - 0x238
  unsigned long v52; // d0 | stack - 0x128 | stack - 0x228
  unsigned long v53; // q0 | stack - 0x120 | stack - 0x220
  unsigned long v54; // d1 | stack - 0x118 | stack - 0x218
  unsigned long v55; // q1 | stack - 0x110 | stack - 0x210
  unsigned long v56; // d1 | stack - 0x108 | stack - 0x208
  unsigned long v57; // q1 | stack - 0x100 | stack - 0x200
  unsigned long v58; // d0 | stack - 0x1f8 | stack - 0xf8
  unsigned long v59; // q0 | stack - 0x1f0 | stack - 0xf0
  unsigned long v60; // d0 | stack - 0x1e8 | stack - 0xe8
  unsigned long v61; // q0 | stack - 0x1e0 | stack - 0xe0
  unsigned long v62; // d1 | stack - 0x1d8 | stack - 0xd8
  unsigned long v63; // q1 | stack - 0x1d0 | stack - 0xd0
  unsigned long v64; // d1 | stack - 0x1c8 | stack - 0xc8
  unsigned long v65; // q1 | stack - 0x1c0 | stack - 0xc0
  unsigned long v66; // d0 | stack - 0x1b8 | stack - 0xb8
  unsigned long v67; // q0 | stack - 0x1b0 | stack - 0xb0
  unsigned long v68; // d0 | stack - 0x1a8 | stack - 0xa8
  unsigned long v69; // q0 | stack - 0x1a0 | stack - 0xa0
  unsigned long v70; // d1 | stack - 0x198 | stack - 0x98
  unsigned long v71; // q1 | stack - 0x190 | stack - 0x90
  unsigned long v72; // d0 | stack - 0x188 | stack - 0x88
  unsigned long v73; // q0 | stack - 0x180 | stack - 0x80
  
  v4 = 0;
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread29trailing_user_message_anchors(&v4);
  v3 = v13;
  if (!v13) {
    v10 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECsltTK35yF6pL_14delta_headless("the thread has no trailing user messages to sendassertion failed: k <= self.len()fragment indexes require parent trackingdestination and source slices have different lengths",0x30);
    *(unsigned long *)*a0 = 0xffffffffffffffff;
    *(unsigned long *)&(*a0)[8] = v10;
    if (!v4)
      return;
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v4 << 7,8); // return-dupe
    return;
  }
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread19transcript_snapshot(v5,a1);
  v2 = v12;
  v11 = v3 << 7;
  do {
    v11 -= 0x80;
    __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread28trim_message_edge_whitespace(a1,v5,v11 + v2);
  } while (v11);
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread34prepare_trailing_user_message_seal(&v6,a1,v2,v3);
  if ((char)v6 != '\xff') { // branch-flip
    v44 = (undefined3)(v6 >> 0x28);
    v68 = v37;
    v69 = v38;
    v70 = v39;
    v71 = v40;
    v72 = v41;
    v73 = v42;
    v60 = v29;
    v61 = v30;
    v62 = v31;
    v63 = v32;
    v64 = v33;
    v65 = v34;
    v66 = v35;
    v67 = v36;
    v52 = v21;
    v53 = v22;
    v54 = v23;
    v55 = v24;
    v56 = v25;
    v57 = v26;
    v58 = v27;
    v59 = v28;
    v46 = v15;
    v47 = v16;
    v48 = v17;
    v49 = v18;
    memcpy(&v50,&v19,0x10);
    memcpy(&v51,&v20,0x10);
    v7 = v6;
    v45 = (long)v14;
    v43 = *(unsigned int *)((char *)&v6 + 1);
    v9 = (long)__RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread42commit_prepared_trailing_user_message_seal(a1,&v7);
    if (!v9) {
      __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread8actor_id(v8,a1);
      if (0 <= (long)a3) { // branch-flip
        if (!a3) {
          v9 = (void *)0x1;
label_10192a430:
          v6 = a3;
          v14 = v9;
          v15 = a3;
          __RINvMsF_Csd3o7nXBhynO_6threadNtB6_6Thread20commit_user_messagesNtNtCshxvaOLs88l5_5alloc6string6StringECsltTK35yF6pL_14delta_headless(a1,v2,v3,v8,&v6);
          *(unsigned long *)&v1[8] = v12;
          *(unsigned long *)v1 = v4;
          *a0 = *(unsigned __int128 *)v1;
          *(long *)a0[1] = v13;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotECsltTK35yF6pL_14delta_headless(v5);
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v10 = 1;
        v9 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a3,1);
        if (v9) {
          memcpy(v9,a2,a3);
          goto label_10192a430;
        }
      }
      else {
        v10 = 0;
      }
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v10,a3);
      v9 = v14; // crossjump-dupe
    }
  }
  else {
    v9 = v14;
  }
  *(unsigned long *)*a0 = 0xffffffffffffffff;
  *(void **)&(*a0)[8] = v9;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotECsltTK35yF6pL_14delta_headless(v5);
  if (!v4)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v4 << 7,8);
  return;
}
