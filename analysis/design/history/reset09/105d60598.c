// Generated c pseudocode; not original source.
// Address: 0x105d60598; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsD_NtCs3D23YHuNlAj_7deltadb7historyNtB5_13StoredHistory14reset_timeline(unsigned short *a0,void *a1,long *a2,char (*a3)[16],unsigned long ****a4) // return-dupe x2
{
  unsigned long ****v1; // stack - 0x160 | stack - 0x2d8 | x10 | x22 | x24 | x27 | x3 | x9
  unsigned char v2; // w9
  unsigned long v3; // tmp
  char v4 [16]; // q2 | stack - 0x110 | stack - 0x298
  char v5 [16]; // q0 | stack - 0x278 | stack - 0x358 | stack - 0xf0
  char v6 [16]; // q5 | stack - 0x268 | stack - 0x350 | stack - 0xe0 | x8
  char v7 [16]; // q3 | stack - 0x248 | stack - 0x330 | stack - 0xc0
  char v8 [8]; // d0 | q0 | q1 | stack - 0x180 | stack - 0x278 | stack - 0x2e0 | stack - 0xae | stack - 0xaf | stack - 0xb0 | w8 | x0 | x26 | x8
  bool v9; // tmp
  bool v10; // tmp
  void ****v11 [4]; // d1 | q1 | stack - 0x360 | stack - 0x368 | stack - 0x370 | stack - 0x378 | x0 | x27
  unsigned long ***v12; // stack - 0x348 | x0 | x27
  unsigned long ****v13; // d0 | stack - 0x160 | stack - 0x258 | stack - 0x2c0 | stack - 0x2f0 | stack - 0x90 | x10 | x27 | x28 | x8 | x9
  unsigned long ****v14; // q0 | stack - 0x178 | stack - 0x270 | stack - 0x2a8 | stack - 0x3b0 | stack - 0xa8 | x10 | x8 | x9
  void *v15; // stack - 0x2a8 | x0 | x27 | x9
  char v16 [8]; // q0 | q1 | stack - 0x180 | stack - 0x2b0 | x8
  undefined16 v17 [2]; // q0 | stack - 0x80
  char v18 [16]; // q0 | stack - 0x180 | stack - 0x2e0 | stack - 0xb0
  unsigned long ****v19; // d0 | stack - 0x160 | stack - 0x290 | stack - 0x378 | x10 | x25 | x27 | x8 | x9
  unsigned char v20; // stack - 0xb0 | w8
  unsigned long v21; // d0 | d1 | stack - 0x170 | stack - 0x268 | stack - 0x350 | stack - 0xa0 | x8
  void ****v22; // q0 | stack - 0x298 | x8
  unsigned long ****v23; // d1 | q0 | stack - 0x158 | stack - 0x160 | stack - 0x178 | stack - 0x288 | stack - 0x370 | stack - 0x90 | stack - 0xa8 | x10 | x24 | x27 | x28 | x8 | x9
  bool v24; // tmpzr | zr
  unsigned long ***v25; // x0 | x27
  void ****v26; // stack - 0x2a8 | stack - 0x328 | x0 | x10 | x19 | x27 | x9
  long v27; // x0
  void *v28; // stack - 0x2a8 | stack - 0x2b0 | x0 | x27 | x28
  long v29; // x20 | x8
  unsigned long v30; // d3 | stack - 0x358 | x10 | x17 | x19 | x9
  long v31; // x10
  unsigned long v32; // x11 | x16
  unsigned long v33; // x11
  long v34; // x12
  unsigned char v35; // b0 | d0 | h0 | s0 | w13
  void *****v36; // x19 | x23
  unsigned long *v37; // x19
  unsigned long ****v38; // stack - 0x158 | stack - 0x160 | stack - 0x178 | stack - 0x288 | stack - 0x2d8 | stack - 0x90 | stack - 0xa8 | x10 | x21 | x22 | x24 | x27 | x28 | x3 | x8 | x9
  unsigned long ****v39; // stack - 0x290 | stack - 0x2d8 | x0 | x22 | x24 | x25 | x3 | x8
  undefined8 v40; // stack - 0x180 | x0 | x19 | x26 | x9
  unsigned long ****v41; // stack - 0x128 | stack - 0x160 | stack - 0x178 | stack - 0x258 | stack - 0x288 | stack - 0x90 | stack - 0xa8 | x10 | x20 | x27 | x28 | x8 | x9
  char v42 [16]; // q0 | stack - 0xb0
  unsigned long v43; // d0 | d2 | stack - 0xb0
  long v44; // stack - 0x250 | stack - 0x3c0 | x10 | x11 | x9
  void ****v45; // d1 | stack - 0x278 | stack - 0x3b8 | x8
  void ****v46; // stack - 0x178 | stack - 0x2a8 | stack - 0x3b0 | x10 | x8 | x9
  unsigned long v47; // stack - 0x180 | stack - 0x3a0 | x8
  unsigned long ***v48; // stack - 0x298 | stack - 0x380 | x8
  unsigned long v49; // stack - 0x358 | x10 | x19 | x8 | x9
  unsigned long v50; // stack - 0x268 | stack - 0x350 | x8
  char v51 [16]; // q4 | stack - 0x258 | stack - 0x340
  unsigned long v52; // stack - 0x330
  void ****v53; // stack - 0x328 | x10 | x19 | x8 | x9
  char v54 [16]; // d0 | d1 | q0 | stack - 0x170 | stack - 0x268 | stack - 0x320 | stack - 0xa0
  unsigned long v55; // q1 | stack - 0x168 | stack - 0x260 | stack - 0x310 | stack - 0x98 | x8 | x9
  long v56; // d0 | stack - 0x170 | stack - 0x2a0 | stack - 0x300
  void ****v57; // q0 | stack - 0x168 | stack - 0x298 | stack - 0x2f8
  unsigned long ****v58; // stack - 0x290 | stack - 0x2f0 | x8
  char v59 [16]; // q1 | stack - 0x170 | stack - 0x2a0 | stack - 0x2c8 | stack - 0x2d0 | stack - 0x98 | stack - 0xa0
  unsigned long ****v60; // stack - 0x160 | stack - 0x2c0 | x8
  long v61; // d0 | d1 | ram 0x107801850 | stack - 0x2a0 | x8
  long v62; // d1 | stack - 0x150 | stack - 0x280 | x8
  void ****v63; // d1 | q1 | stack - 0x148 | stack - 0x278 | stack - 0x360 | stack - 0x3b8 | x8
  unsigned long ****v64; // q0 | q1 | stack - 0x140 | stack - 0x178 | stack - 0x270 | stack - 0xa8 | x8
  unsigned long ***v65; // q0 | stack - 0x260 | stack - 0x348
  unsigned long ****v66; // stack - 0x160 | stack - 0x258 | stack - 0x90 | stack - 0xa8 | x28 | x8
  long v67; // stack - 0x250 | stack - 0x3c0 | stack - 0xa0 | x10 | x11
  unsigned long v68; // stack - 0x248 | stack - 0x330 | stack - 0x98
  void ****v69; // stack - 0x240 | stack - 0x328 | stack - 0x90 | x8
  unsigned long v70; // stack - 0x238
  unsigned long v71; // stack - 0x208
  unsigned long v72; // stack - 0x1e0
  unsigned long v73; // stack - 0x1d8
  unsigned long v74; // stack - 0x1d0
  unsigned long v75; // stack - 0x1c8
  unsigned long v76; // stack - 0x1c0
  unsigned long v77; // stack - 0x1b8
  unsigned long ***v78; // d0 | stack - 0x1b0
  unsigned long ***v79; // q0 | stack - 0x1a8
  unsigned long ***v80; // d1 | stack - 0x1a0
  unsigned long ***v81; // q1 | stack - 0x198
  unsigned long ***v82; // stack - 0x190 | x8
  char v83 [16]; // d0 | d1 | q0 | q1 | stack - 0x170 | stack - 0x260 | stack - 0x268 | stack - 0x2a0 | stack - 0x2d0 | stack - 0x300 | stack - 0x98 | stack - 0xa0 | x8
  unsigned long ****v84; // q0 | stack - 0x158 | stack - 0x160 | stack - 0x178 | stack - 0x288 | stack - 0x90 | stack - 0xa8 | x10 | x21 | x24 | x27 | x28 | x8 | x9
  long v85; // d1 | stack - 0x150
  void ****v86; // d1 | q1 | stack - 0x148 | stack - 0x278 | stack - 0x3b8 | x8
  unsigned long ****v87; // stack - 0x140 | x8
  unsigned long v88; // q0 | stack - 0x138 | stack - 0x318
  unsigned long v89; // stack - 0x130 | stack - 0x310 | x8
  unsigned long ****v90; // stack - 0x128 | stack - 0x160 | stack - 0x258 | stack - 0x90 | x20 | x28 | x8
  long v91; // stack - 0x120 | stack - 0x250 | stack - 0x3c0 | x10 | x11 | x9
  void ****v92; // d1 | stack - 0x100 | stack - 0x370
  unsigned long v93; // stack - 0xf8
  char v94 [16]; // q4 | stack - 0x258 | stack - 0x340 | stack - 0xd0
  unsigned char v95; // stack - 0xaf | w8
  undefined6 v96; // stack - 0xae
  unsigned long ****v97; // q0 | stack - 0x258 | stack - 0x2d8 | stack - 0xa8 | x10 | x8
  unsigned long v98; // stack - 0x250 | stack - 0xa0
  unsigned long v99; // stack - 0x248 | stack - 0x2c8 | stack - 0x98
  unsigned long ****v100; // stack - 0x240 | stack - 0x258 | stack - 0x2c0 | stack - 0x90 | x28 | x8
  
  v41 = (unsigned long ****)0x517cc1b727220a95;
  if (((long *)a1)[0x4d]) {
    v29 = *(long *)*a3;
    v2 = ((unsigned char *)*a3)[8];
    v30 = (unsigned long)v2 ^ ((unsigned long)(v29 * 0x517cc1b727220a95) >> 0x3b | v29 * 0x2f9836e4e44152a0);
    if (v2 != 1) { // branch-flip
      v30 = (v30 * 0x517cc1b727220a95 >> 0x3b | v30 * 0x2f9836e4e44152a0) ^ 0x14;
      v30 = *(unsigned long *)((long)*a3 + 9) ^ (v30 * 0x517cc1b727220a95 >> 0x3b | v30 * 0x2f9836e4e44152a0);
      v30 = *(unsigned long *)&a3[1][1] ^ (v30 * 0x517cc1b727220a95 >> 0x3b | v30 * 0x2f9836e4e44152a0);
      v32 = *(unsigned int *)&a3[1][9];
    }
    else {
      v30 = *(unsigned long *)((long)*a3 + 9) ^ (v30 * 0x517cc1b727220a95 >> 0x3b | v30 * 0x2f9836e4e44152a0);
      v32 = *(unsigned long *)&a3[1][1];
    }
    v31 = 0;
    v32 = (v32 ^ (v30 * 0x517cc1b727220a95 >> 0x3b | v30 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
    v33 = ((unsigned long *)a1)[0x4b];
    v34 = ((long *)a1)[0x4a];
    v35 = v32 >> 0x39;
    v32 &= v33;
    v43 = *(unsigned long *)(v34 + v32);
    v30 = CONCAT17(-((unsigned char)((unsigned long)v43 >> 0x38) == v35),CONCAT16(-((unsigned char)((unsigned long)v43 >> 0x30) == v35),CONCAT15(-((unsigned char)((unsigned long)v43 >> 0x28) == v35),CONCAT14(-((unsigned char)((unsigned long)v43 >> 0x20) == v35),CONCAT13(-((unsigned char)((unsigned long)v43 >> 0x18) == v35),CONCAT12(-((unsigned char)((unsigned long)v43 >> 0x10) == v35),CONCAT11(-((unsigned char)((unsigned long)v43 >> 8) == v35),-((unsigned char)v43 == v35))))))));
    while( true ) {
      v30 &= 0x8080808080808080;
      if (v30) {
        if (v2 & 1) { // branch-flip
          do {
            v3 = (v30 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v30 >> 7 & 0xff00ff00ff00ff) << 8;
            v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
            v27 = v34 + (v32 + ((unsigned long)LZCOUNT(v3 >> 0x20 | v3 << 0x20) >> 3) & v33) * -0x88;
            if (((v29 == *(long *)(v27 + -0x88)) && (*(char *)(v27 + -0x80))) && (*(long *)&a3[1][1] == *(long *)(v27 + -0x77) && *(long *)((long)*a3 + 9) == *(long *)(v27 + -0x7f))) goto label_105d60768;
            v30 = v30 - 1 & v30;
          } while (v30);
        }
        else {
          do {
            v3 = (v30 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v30 >> 7 & 0xff00ff00ff00ff) << 8;
            v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
            v27 = v34 + (v32 + ((unsigned long)LZCOUNT(v3 >> 0x20 | v3 << 0x20) >> 3) & v33) * -0x88;
            if (((v29 == *(long *)(v27 + -0x88)) && (!(*(unsigned char *)(v27 + -0x80) & 1))) && ((*(long *)((long)*a3 + 9) == *(long *)(v27 + -0x7f) && *(long *)&a3[1][1] == *(long *)(v27 + -0x77)) && *(int *)&a3[1][9] == *(int *)(v27 + -0x6f))) goto label_105d60768;
            v30 = v30 - 1 & v30;
          } while (v30);
        }
      }
      if (NEON_umaxv(CONCAT17(-((char)((unsigned long)v43 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v43 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v43 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v43 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v43 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v43 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v43 >> 8) == '\xff'),-((char)v43 == '\xff')))))))),1) & 1) break;
      v31 += 8;
      v32 = v32 + v31 & v33;
      v43 = *(unsigned long *)(v34 + v32);
      v30 = CONCAT17(-((unsigned char)((unsigned long)v43 >> 0x38) == v35),CONCAT16(-((unsigned char)((unsigned long)v43 >> 0x30) == v35),CONCAT15(-((unsigned char)((unsigned long)v43 >> 0x28) == v35),CONCAT14(-((unsigned char)((unsigned long)v43 >> 0x20) == v35),CONCAT13(-((unsigned char)((unsigned long)v43 >> 0x18) == v35),CONCAT12(-((unsigned char)((unsigned long)v43 >> 0x10) == v35),CONCAT11(-((unsigned char)((unsigned long)v43 >> 8) == v35),-((unsigned char)v43 == v35))))))));
    }
  }
label_105d607b8:
  v48 = NULL;
  v24 = 1;
  v29 = ((long *)a1)[0x51];
label_105d60a28:
  if (v29) {
    v29 = *(long *)*a3;
    v2 = ((unsigned char *)*a3)[8];
    v30 = (unsigned long)v2 ^ ((unsigned long)(v29 * 0x517cc1b727220a95) >> 0x3b | v29 * 0x2f9836e4e44152a0);
    if (v2 != 1) { // branch-flip
      v30 = (v30 * 0x517cc1b727220a95 >> 0x3b | v30 * 0x2f9836e4e44152a0) ^ 0x14;
      v30 = *(unsigned long *)((long)*a3 + 9) ^ (v30 * 0x517cc1b727220a95 >> 0x3b | v30 * 0x2f9836e4e44152a0);
      v30 = *(unsigned long *)&a3[1][1] ^ (v30 * 0x517cc1b727220a95 >> 0x3b | v30 * 0x2f9836e4e44152a0);
      v32 = *(unsigned int *)&a3[1][9];
    }
    else {
      v30 = *(unsigned long *)((long)*a3 + 9) ^ (v30 * 0x517cc1b727220a95 >> 0x3b | v30 * 0x2f9836e4e44152a0);
      v32 = *(unsigned long *)&a3[1][1];
    }
    v31 = 0;
    v32 = (v32 ^ (v30 * 0x517cc1b727220a95 >> 0x3b | v30 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
    v33 = ((unsigned long *)a1)[0x4f];
    v34 = ((long *)a1)[0x4e];
    v35 = v32 >> 0x39;
    v32 &= v33;
    v43 = *(unsigned long *)(v34 + v32);
    v30 = CONCAT17(-((unsigned char)((unsigned long)v43 >> 0x38) == v35),CONCAT16(-((unsigned char)((unsigned long)v43 >> 0x30) == v35),CONCAT15(-((unsigned char)((unsigned long)v43 >> 0x28) == v35),CONCAT14(-((unsigned char)((unsigned long)v43 >> 0x20) == v35),CONCAT13(-((unsigned char)((unsigned long)v43 >> 0x18) == v35),CONCAT12(-((unsigned char)((unsigned long)v43 >> 0x10) == v35),CONCAT11(-((unsigned char)((unsigned long)v43 >> 8) == v35),-((unsigned char)v43 == v35))))))));
    while( true ) {
      v30 &= 0x8080808080808080;
      if (v30) {
        if (v2 & 1) { // branch-flip
          do {
            v3 = (v30 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v30 >> 7 & 0xff00ff00ff00ff) << 8;
            v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
            v27 = v34 + (v32 + ((unsigned long)LZCOUNT(v3 >> 0x20 | v3 << 0x20) >> 3) & v33) * -0x48;
            if (((v29 == *(long *)(v27 + -0x48)) && (*(char *)(v27 + -0x40))) && (*(long *)&a3[1][1] == *(long *)(v27 + -0x37) && *(long *)((long)*a3 + 9) == *(long *)(v27 + -0x3f))) goto label_105d60954;
            v30 = v30 - 1 & v30;
          } while (v30);
        }
        else {
          do {
            v3 = (v30 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v30 >> 7 & 0xff00ff00ff00ff) << 8;
            v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
            v27 = v34 + (v32 + ((unsigned long)LZCOUNT(v3 >> 0x20 | v3 << 0x20) >> 3) & v33) * -0x48;
            if (((v29 == *(long *)(v27 + -0x48)) && (!(*(unsigned char *)(v27 + -0x40) & 1))) && ((*(long *)((long)*a3 + 9) == *(long *)(v27 + -0x3f) && *(long *)&a3[1][1] == *(long *)(v27 + -0x37)) && *(int *)&a3[1][9] == *(int *)(v27 + -0x2f))) goto label_105d60954;
            v30 = v30 - 1 & v30;
          } while (v30);
        }
      }
      if (NEON_umaxv(CONCAT17(-((char)((unsigned long)v43 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v43 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v43 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v43 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v43 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v43 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v43 >> 8) == '\xff'),-((char)v43 == '\xff')))))))),1) & 1) break;
      v31 += 8;
      v32 = v32 + v31 & v33;
      v43 = *(unsigned long *)(v34 + v32);
      v30 = CONCAT17(-((unsigned char)((unsigned long)v43 >> 0x38) == v35),CONCAT16(-((unsigned char)((unsigned long)v43 >> 0x30) == v35),CONCAT15(-((unsigned char)((unsigned long)v43 >> 0x28) == v35),CONCAT14(-((unsigned char)((unsigned long)v43 >> 0x20) == v35),CONCAT13(-((unsigned char)((unsigned long)v43 >> 0x18) == v35),CONCAT12(-((unsigned char)((unsigned long)v43 >> 0x10) == v35),CONCAT11(-((unsigned char)((unsigned long)v43 >> 8) == v35),-((unsigned char)v43 == v35))))))));
    }
  }
  v50 = 0;
  v10 = 1;
label_105d60a34:
  v40 = (void *****)&v13;
  v36 = &v14;
  if (__RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionINtB1d_15HistorySnapshotNtNtB1f_7storage16StorageAllocatorNtB1d_19DurableWorktreeFileEB2n_E3getB1b_EB1f_((long)a1 + 0x248,a4)) { // branch-flip
    v41 = (unsigned long ****)a4[1];
    v39 = (unsigned long ****)*a4;
    if (a4[4] <= (unsigned long ****)0x1) {
      v41 = (unsigned long ****)a4[4];
      v39 = a4;
    }
    v38 = (unsigned long ****)((long)v41 << 5);
    if (2 <= v41) { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v40 = (void *****)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v38,8);
      if (!v40) {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v38); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      memcpy((void *)v40,v39,(unsigned long)v38);
      *(unsigned long *)v8 = v40;
      v13 = v41;
    }
    else {
      memcpy(v8,v39,(unsigned long)v38);
      v36 = (void *****)v40;
      v40 = *(unsigned long *)v8;
    }
    *v36 = v41;
    v41 = v14;
    if (v13 <= (unsigned long ****)0x1) {
      v41 = v13;
      v40 = (char[8])v8;
    }
    v38 = (unsigned long ****)&v15;
    v39 = (unsigned long ****)((long)v41 << 5);
    if (v41 <= (unsigned long ****)0x1) {
      memcpy(v38,(void *)v40,(unsigned long)v39);
      v29 = 0x20;
label_105d60b70:
      v44 = 0;
      v9 = 0;
      v63 = (void ****)*(unsigned long *)v8;
      v64 = v14;
      *(unsigned long *****)((long)v38 + v29) = v41;
      *(unsigned long *)v16 = 1;
      v47 = 1;
      v62 = 1;
      v21 = *(unsigned long *)v83;
      v65 = (unsigned long ***)*(unsigned long *)&v83[8];
      v66 = v13;
      v67 = 0;
      v56 = v61;
      v57 = v22;
      v58 = v19;
      v55 = *(unsigned long *)&v83[8];
      v45 = (void ****)*(unsigned long *)v8;
      v46 = v15;
      *(unsigned long *)&v54[8] = *(unsigned long *)v83;
      *(unsigned long *)v54 = (unsigned long)v14;
      v38 = v23;
      v41 = v13;
      goto label_105d60ea0;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v28 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v39,8);
    if (v28) {
      memcpy(v28,(void *)v40,(unsigned long)v39);
      v15 = v28;
      v29 = 8;
      v23 = v41;
      goto label_105d60b70;
    }
label_105d61544:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v39);
    a4 = v38;
  }
  else {
    if (((long *)a1)[0x4d]) {
      v29 = *(long *)*a3;
      v2 = ((unsigned char *)*a3)[8];
      v30 = (unsigned long)v2 ^ ((unsigned long)(v29 * 0x517cc1b727220a95) >> 0x3b | v29 * 0x2f9836e4e44152a0);
      if (v2 != 1) { // branch-flip
        v30 = (v30 * 0x517cc1b727220a95 >> 0x3b | v30 * 0x2f9836e4e44152a0) ^ 0x14;
        v30 = *(unsigned long *)((long)*a3 + 9) ^ (v30 * 0x517cc1b727220a95 >> 0x3b | v30 * 0x2f9836e4e44152a0);
        v30 = *(unsigned long *)&a3[1][1] ^ (v30 * 0x517cc1b727220a95 >> 0x3b | v30 * 0x2f9836e4e44152a0);
        v32 = *(unsigned int *)&a3[1][9];
      }
      else {
        v30 = *(unsigned long *)((long)*a3 + 9) ^ (v30 * 0x517cc1b727220a95 >> 0x3b | v30 * 0x2f9836e4e44152a0);
        v32 = *(unsigned long *)&a3[1][1];
      }
      v31 = 0;
      v32 = (v32 ^ (v30 * 0x517cc1b727220a95 >> 0x3b | v30 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
      v33 = ((unsigned long *)a1)[0x4b];
      v34 = ((long *)a1)[0x4a];
      v35 = v32 >> 0x39;
      v32 &= v33;
      v43 = *(unsigned long *)(v34 + v32);
      v30 = CONCAT17(-((unsigned char)((unsigned long)v43 >> 0x38) == v35),CONCAT16(-((unsigned char)((unsigned long)v43 >> 0x30) == v35),CONCAT15(-((unsigned char)((unsigned long)v43 >> 0x28) == v35),CONCAT14(-((unsigned char)((unsigned long)v43 >> 0x20) == v35),CONCAT13(-((unsigned char)((unsigned long)v43 >> 0x18) == v35),CONCAT12(-((unsigned char)((unsigned long)v43 >> 0x10) == v35),CONCAT11(-((unsigned char)((unsigned long)v43 >> 8) == v35),-((unsigned char)v43 == v35))))))));
      while( true ) {
        v30 &= 0x8080808080808080;
        if (v30) {
          if (v2 & 1) { // branch-flip
            do {
              v3 = (v30 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v30 >> 7 & 0xff00ff00ff00ff) << 8;
              v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
              v27 = v34 + (v32 + ((unsigned long)LZCOUNT(v3 >> 0x20 | v3 << 0x20) >> 3) & v33) * -0x88;
              if (((v29 == *(long *)(v27 + -0x88)) && (*(char *)(v27 + -0x80))) && (*(long *)&a3[1][1] == *(long *)(v27 + -0x77) && *(long *)((long)*a3 + 9) == *(long *)(v27 + -0x7f))) goto label_105d60d30;
              v30 = v30 - 1 & v30;
            } while (v30);
          }
          else {
            do {
              v3 = (v30 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v30 >> 7 & 0xff00ff00ff00ff) << 8;
              v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
              v27 = v34 + (v32 + ((unsigned long)LZCOUNT(v3 >> 0x20 | v3 << 0x20) >> 3) & v33) * -0x88;
              if (((v29 == *(long *)(v27 + -0x88)) && (!(*(unsigned char *)(v27 + -0x80) & 1))) && ((*(long *)((long)*a3 + 9) == *(long *)(v27 + -0x7f) && *(long *)&a3[1][1] == *(long *)(v27 + -0x77)) && *(int *)&a3[1][9] == *(int *)(v27 + -0x6f))) goto label_105d60d30;
              v30 = v30 - 1 & v30;
            } while (v30);
          }
        }
        if (NEON_umaxv(CONCAT17(-((char)((unsigned long)v43 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v43 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v43 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v43 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v43 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v43 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v43 >> 8) == '\xff'),-((char)v43 == '\xff')))))))),1) & 1) break;
        v31 += 8;
        v32 = v32 + v31 & v33;
        v43 = *(unsigned long *)(v34 + v32);
        v30 = CONCAT17(-((unsigned char)((unsigned long)v43 >> 0x38) == v35),CONCAT16(-((unsigned char)((unsigned long)v43 >> 0x30) == v35),CONCAT15(-((unsigned char)((unsigned long)v43 >> 0x28) == v35),CONCAT14(-((unsigned char)((unsigned long)v43 >> 0x20) == v35),CONCAT13(-((unsigned char)((unsigned long)v43 >> 0x18) == v35),CONCAT12(-((unsigned char)((unsigned long)v43 >> 0x10) == v35),CONCAT11(-((unsigned char)((unsigned long)v43 >> 8) == v35),-((unsigned char)v43 == v35))))))));
      }
    }
label_105d60e94:
    v9 = 1;
    v47 = 2;
label_105d60ea0:
    v39 = (unsigned long ****)a4[1];
    v1 = (unsigned long ****)*a4;
    if (a4[4] <= (unsigned long ****)0x1) {
      v39 = (unsigned long ****)a4[4];
      v1 = a4;
    }
    v40 = (void *****)((long)v39 << 5);
    if (v39 <= (unsigned long ****)0x1) {
      v36 = &v19;
      memcpy(v16,v1,(unsigned long)v40);
label_105d60f38:
      *v36 = v39;
      *(unsigned __int128 *)v8 = *a3;
      *(unsigned __int128 *)v83 = a3[1];
      __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag14reset_timeline(&v20,(long)a1 + 0x158,v8,v16);
      if (v20 & 1) {
        *(unsigned long *****)&a0[4] = v97;
        *(char *)a0 = 1;
label_105d613c4:
        if (!v9) {
          if ((unsigned long ****)0x2 <= v38)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46,(long)v38 << 5,8);
          if ((unsigned long ****)0x2 <= v41)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v45,(long)v41 << 5,8);
        }
        if ((!v10) && ((void ****)0x2 <= v53))
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,(long)v53 << 5,8);
        if ((!v24) && (2 <= v49))
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11[0],v49 << 5,8);
        if (a4[4] <= 1)
          return;
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*a4,(long)a4[4] << 5,8);
        return;
      }
      if (!(v95 & 1)) {
        *a0 = 0;
        goto label_105d613c4;
      }
      v43 = ((unsigned long *)a1)[0x5a];
      v97 = ((unsigned long *****)a1)[0x5b];
      v96 = (undefined6)((unsigned long)v43 >> 0x10);
      v95 = (unsigned long)v43 >> 8;
      v20 = v43;
      *(unsigned __int128 *)v16 = *a3;
      v22 = SUB168(a3[1],8);
      v61 = SUB168(a3[1],0);
      (**(void **)(*(long *)(*a2 + 0x38) + 0xe0))(v8,*(unsigned long *)(*a2 + 0x30),&v20,v16);
      if (*(unsigned int *)v8 != -1) {
        v19 = v13;
        v23 = v84;
        v62 = v85;
        v63 = v86;
        v64 = v87;
        memcpy(&v16,&v8,0x10);
        v22 = SUB168(*(unsigned __int128 *)v83,8);
        v61 = SUB168(*(unsigned __int128 *)v83,0);
        *(unsigned long *)&a0[4] = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3newNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorEBR_(v16);
        *(char *)a0 = 1;
        goto label_105d613c4;
      }
      if (!((long *)a1)[0x78]) {
        __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("stored history latest state was not migratedtimeline existence was checked abovecandidate versions come from the snapshot cacherecent snapshot versions are initializedmerge preview requires a worktree mergemerge preview base is missing its worktreemerge preview incoming side is missing its worktreemerge preview target was not materializedmerge preview target is missing its worktreemerge preview result is missing its worktreetimeline runtime state was initialized above",0x2c,0x109939870);
label_105d6152c:
        __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("a loaded history dag stores its deltas in the history schema tablesinternal error: entered unreachable code: timeline existence was checked before staging the epochhistory dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x43,0x10994ba08);
        goto label_105d61544;
      }
      v78 = *a4;
      v79 = a4[1];
      v80 = a4[2];
      v81 = a4[3];
      v82 = a4[4];
      v72 = 0;
      v73 = 0;
      v74 = 0;
      v75 = 0;
      v77 = 0;
      v76 = 0;
      *(unsigned __int128 *)v16 = ZEXT816(8) << 0x40;
      v61 = dat_107801850;
      v22 = (void ****)dat_107801858;
      *(unsigned __int128 *)v8 = *a3;
      *(unsigned __int128 *)v83 = a3[1];
      __RNvMsu_NtCs3D23YHuNlAj_7deltadb7historyNtB5_24StoredHistoryLatestState16replace_timeline((long)a1 + 0x3c0,v8,v16);
      if (v9) {
        __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtBS_7history20LocalCheckpointStateINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6removeBO_EBS_(v16,(long)a1 + 0x250,a3);
        if (!*(unsigned long *)v16) goto label_105d61170;
label_105d6114c:
        if (*(long *)v16 != 2) {
          if ((unsigned long ****)0x2 <= v23)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,(long)v23 << 5,8);
          goto label_105d61170;
        }
      }
      else {
        v14 = v46;
        *(unsigned long *)v8 = (char[8])v47;
        *(unsigned long *)&v83[8] = (unsigned long)v57;
        *(unsigned long *)v83 = v56;
        v13 = v58;
        v85 = 1;
        v86 = v45;
        v87 = (unsigned long ****)*(unsigned long *)v54;
        v88 = *(unsigned long *)&v54[8];
        v89 = v55;
        v91 = v44;
        v42 = *a3;
        v97 = SUB168(v42,8);
        v96 = SUB166(v42,2);
        v95 = SUB161(v42,1);
        v20 = SUB161(v42,0);
        v99 = SUB168(a3[1],8);
        v98 = SUB168(a3[1],0);
        v84 = v38;
        v90 = v41;
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtBR_7history20LocalCheckpointStateINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(v16,(long)a1 + 0x250,&v20,v8);
        if (*(unsigned long *)v16) goto label_105d6114c;
label_105d61170:
        if ((v62) && ((unsigned long ****)0x2 <= v66))
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v63,(long)v66 << 5,8);
      }
      __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtBS_7history14HistoryVersionINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6removeBO_EBS_(v16,(long)a1 + 0x270,a3);
      if ((*(unsigned long *)v16) && ((unsigned long ****)0x2 <= v23))
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,(long)v23 << 5,8);
      __RNvMsD_NtCs3D23YHuNlAj_7deltadb7historyNtB5_13StoredHistory35initialize_recent_snapshot_versions(a1);
      *(unsigned long *)&v5[8] = v49;
      *(unsigned long *)v5 = (unsigned long)v11[3];
      *(unsigned long *)&v4[8] = (unsigned long)v11[0];
      *(unsigned long *)v4 = (unsigned long)v48;
      v92 = v11[1];
      v93 = (unsigned long)v11[2];
      *(unsigned long *)&v7[8] = (unsigned long)v53;
      *(unsigned long *)v7 = v52;
      *(unsigned long *)&v6[8] = (unsigned long)v12;
      *(unsigned long *)v6 = v50;
      memcpy(&v94,&v51,0x10);
      v65 = v12;
      v21 = v50;
      v19 = v11[0];
      v64 = (unsigned long ****)v49;
      v63 = v11[3];
      v67 = SUB168(*(unsigned __int128 *)v51,8);
      v66 = SUB168(*(unsigned __int128 *)v51,0);
      v69 = v53;
      v68 = v52;
      v23 = v11[1];
      v62 = (long)v11[2];
      v61 = 2;
      v70 = 2;
      v71 = 2;
      if (v48 != (unsigned long ***)0x2) { // branch-flip
        if (v48) { // branch-flip
          v24 = 0;
          v29 = 0x18;
        }
        else {
          if (!(v50 & 0xfffffffffffffffd)) goto label_105d614e8;
          v24 = 1;
          v29 = 0x48;
        }
        v42 = *(char (*)[16])((long)&v15 + v29);
        v97 = SUB168(v42,8);
        v96 = SUB166(v42,2);
        v95 = SUB161(v42,1);
        v20 = SUB161(v42,0);
        v99 = SUB168(*(char (*)[16])((long)&v22 + v29),8);
        v98 = SUB168(*(char (*)[16])((long)&v22 + v29),0);
        v100 = *(unsigned long *****)((long)&v23 + v29);
        v22 = (void ****)v48;
        if (((__RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionINtB1d_15HistorySnapshotNtNtB1f_7storage16StorageAllocatorNtB1d_19DurableWorktreeFileEB2n_E3getB1b_EB1f_((long)a1 + 0x248,&v20)) && (!(__RNvMsD_NtCs3D23YHuNlAj_7deltadb7historyNtB5_13StoredHistory30snapshot_has_non_evolution_pin(a1,&v20) & 1))) && (!(__RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionyINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_EBS_((long)a1 + 0x290,&v20) & 1))) {
          v8[1] = v95;
          v8[0] = v20;
          memcpy(&v8[2],&v96,6);
          v14 = v97;
          *(unsigned long *)&v83[8] = v99;
          *(unsigned long *)v83 = v98;
          v13 = v100;
          __RNvMsD_NtCs3D23YHuNlAj_7deltadb7historyNtB5_13StoredHistory21touch_recent_snapshot(a1,v8);
        }
        else if ((unsigned long ****)0x2 <= v100)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT62(v96,CONCAT11(v95,v20)),(long)v100 << 5,8);
        if (((!v24) && (v21)) && (v21 != 2)) {
          v96 = (undefined6)((unsigned long)v65 >> 0x10);
          v95 = (unsigned long)v65 >> 8;
          v20 = (unsigned char)v65;
          v97 = v66;
          v98 = v67;
          v99 = v68;
          v100 = v69;
          if (((__RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionINtB1d_15HistorySnapshotNtNtB1f_7storage16StorageAllocatorNtB1d_19DurableWorktreeFileEB2n_E3getB1b_EB1f_((long)a1 + 0x248,&v20)) && (!(__RNvMsD_NtCs3D23YHuNlAj_7deltadb7historyNtB5_13StoredHistory30snapshot_has_non_evolution_pin(a1,&v20) & 1))) && (!(__RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionyINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_EBS_((long)a1 + 0x290,&v20) & 1))) {
            v8[1] = v95;
            v8[0] = v20;
            memcpy(&v8[2],&v96,6);
            v14 = v97;
            *(unsigned long *)&v83[8] = v99;
            *(unsigned long *)v83 = v98;
            v13 = v100;
            __RNvMsD_NtCs3D23YHuNlAj_7deltadb7historyNtB5_13StoredHistory21touch_recent_snapshot(a1,v8);
          }
          else if ((void ****)0x2 <= v100)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT62(v96,CONCAT11(v95,v20)),(long)v100 << 5,8);
        }
      }
      else {
        v37 = &v21;
        v29 = 1;
        v22 = (void ****)0x2;
        do {
          if ((*v37) && (2 <= v37[5]))
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v37[1],v37[5] << 5,8);
          v37 = &v37[6];
          v24 = v29 != 1;
          v29 += 1;
        } while (v24);
      }
label_105d614e8:
      *a0 = 0x100;
      return;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v28 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v40,8);
    if (v28) {
      v36 = &v15;
      memcpy(v28,v1,(unsigned long)v40);
      *(unsigned long *)v16 = (char[8])v28;
      v19 = v39;
      goto label_105d60f38;
    }
  }
  v38 = a4;
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v40);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v38);
label_105d60768:
  if (!(*(unsigned int *)(v27 + -0x68) & 1)) goto label_105d607b8;
  v30 = *(unsigned long *)(v27 + -0x58);
  v40 = (char[8])*(void *****)(v27 + -0x60);
  if (*(unsigned long *)(v27 + -0x40) <= 1) {
    v30 = *(unsigned long *)(v27 + -0x40);
    v40 = (char[8])(void *****)(v27 + -0x60);
  }
  v38 = (unsigned long ****)v11;
  v39 = (unsigned long ****)(v30 << 5);
  if (2 <= v30) { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v26 = (void ****)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v39,8);
    if (!v26) goto label_105d61544;
    memcpy(v26,(void *)v40,(unsigned long)v39);
    v11[0] = v26;
    v29 = 8;
    v49 = v30;
  }
  else {
    memcpy(v38,(void *)v40,(unsigned long)v39);
    v29 = 0x20;
  }
  v24 = 0;
  *(unsigned long *)((long)v38 + v29) = v30;
  v48 = (unsigned long ***)0x1;
  v29 = ((long *)a1)[0x51];
  goto label_105d60a28;
label_105d60954:
  v26 = *(void *****)(v27 + -0x20);
  v40 = (char[8])*(void *****)(v27 + -0x28);
  if (*(void *****)(v27 + -8) <= (void ****)0x1) {
    v26 = *(void *****)(v27 + -8);
    v40 = (char[8])(void *****)(v27 + -0x28);
  }
  v38 = &v12;
  v39 = (unsigned long ****)((long)v26 << 5);
  if (v26 <= (void ****)0x1) {
    memcpy(v38,(void *)v40,(unsigned long)v39);
    v29 = 0x20;
label_105d609d0:
    v10 = 0;
    *(void *****)((long)v38 + v29) = v26;
    v50 = 1;
    goto label_105d60a34;
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v25 = (unsigned long ***)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v39,8);
  if (v25) {
    memcpy(v25,(void *)v40,(unsigned long)v39);
    v12 = v25;
    v29 = 8;
    v53 = v26;
    goto label_105d609d0;
  }
  goto label_105d61544;
label_105d60d30:
  if (*(long *)(v27 + -0x68) != 1) goto label_105d60e94;
  v1 = *(unsigned long *****)(v27 + -0x58);
  v39 = *(unsigned long *****)(unsigned long ****)(v27 + -0x60);
  if (*(unsigned long *****)(v27 + -0x40) <= (unsigned long ****)0x1) {
    v1 = *(unsigned long *****)(v27 + -0x40);
    v39 = (unsigned long ****)(v27 + -0x60);
  }
  v38 = (unsigned long ****)((long)v1 << 5);
  if (2 <= v1) { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v40 = (void *****)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v38,8);
    if (!v40) {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v38);
    }
    memcpy((void *)v40,v39,(unsigned long)v38);
    *(unsigned long *)v8 = v40;
    v13 = v1;
  }
  else {
    memcpy(v8,v39,(unsigned long)v38);
    v36 = (void *****)v40;
  }
  *v36 = v1;
  memcpy(&v16,&v8,0x10);
  v22 = SUB168(*(unsigned __int128 *)v83,8);
  v61 = SUB168(*(unsigned __int128 *)v83,0);
  v19 = v13;
  if (!__RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionINtB1d_15HistorySnapshotNtNtB1f_7storage16StorageAllocatorNtB1d_19DurableWorktreeFileEB2n_E3getB1b_EB1f_((long)a1 + 0x248,v16)) {
label_105d60e78:
    if ((unsigned long ****)0x2 <= v19)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v16,(long)v19 << 5,8);
    goto label_105d60e94;
  }
  memcpy(&v18,&v8,0x10);
  memcpy(&v59,&v83,0x10);
  v60 = v13;
  memcpy(&v16,&v8,0x10);
  v22 = SUB168(*(unsigned __int128 *)v83,8);
  v61 = SUB168(*(unsigned __int128 *)v83,0);
  v19 = v13;
  if (!(__RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag15version_reaches((long)a1 + 0x158,a4,v16) & 1)) goto label_105d60e78;
  v97 = SUB168(*(unsigned __int128 *)v18,8);
  v96 = SUB166(*(unsigned __int128 *)v18,2);
  v95 = SUB161(*(unsigned __int128 *)v18,1);
  v20 = SUB161(*(unsigned __int128 *)v18,0);
  v99 = SUB168(*(unsigned __int128 *)v59,8);
  v98 = SUB168(*(unsigned __int128 *)v59,0);
  v100 = v60;
  memcpy(&v8,&v18,0x10);
  memcpy(&v83,&v59,0x10);
  v13 = v60;
  if (((unsigned char *)a1)[0x234] & 1) {
    *(unsigned __int128 *)v17[0] = *(char (*)[16])((long)a1 + 0x235);
    *(unsigned long *)&v18[8] = (unsigned long)a4;
    *(unsigned long *)v18 = (unsigned long)v17;
    *(unsigned long *)&v59[8] = v99;
    *(unsigned long *)v59 = (unsigned long)v8;
    __RINvNtCs3D23YHuNlAj_7deltadb7storage23with_active_transactionINtNtNtCshxvaOLs88l5_5alloc3vec9into_iter8IntoIterNtNtB4_7history12DeltaBatchIdENCNvMsj_NtB1N_3dagNtB2n_10HistoryDag17delta_ids_between0EB4_(v16,v18,0x10994bb28);
    if (v15 != v22) { // branch-flip
      v44 = 0;
      v26 = v15;
      do {
        if (*(char *)&v26[1] == '\x02') break;
        v26 = &v26[4];
        v44 += 1;
      } while (v26 != v22);
    }
    else {
      v44 = 0;
    }
    if (v61)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v16,v61 << 5,8);
    v41 = v97;
    v40 = (char[8])CONCAT62(v96,CONCAT11(v95,v20));
    if (v100 <= (unsigned long ****)0x1) {
      v41 = v100;
      v40 = (char[8])&v20;
    }
    v38 = (unsigned long ****)&v15;
    v39 = (unsigned long ****)((long)v41 << 5);
    if (2 <= v41) { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v28 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v39,8);
      if (!v28) goto label_105d61544;
      memcpy(v28,(void *)v40,(unsigned long)v39);
      v15 = v28;
      v29 = 8;
      v23 = v41;
    }
    else {
      memcpy(v38,(void *)v40,(unsigned long)v39);
      v29 = 0x20;
    }
    v9 = 0;
    *(unsigned long *****)((long)v38 + v29) = v41;
    *(unsigned long *)v16 = 1;
    v47 = 1;
    v62 = 1;
    v45 = (void ****)CONCAT62(v96,CONCAT11(v95,v20));
    v64 = v97;
    v21 = v98;
    v65 = (unsigned long ***)v99;
    v55 = v99;
    v66 = v100;
    v46 = v15;
    v56 = v61;
    v57 = v22;
    v58 = v19;
    *(unsigned long *)&v54[8] = v98;
    *(unsigned long *)v54 = (unsigned long)v97;
    v38 = v23;
    v41 = v100;
    v63 = v45;
    v67 = v44;
    goto label_105d60ea0;
  }
  goto label_105d6152c;
}
