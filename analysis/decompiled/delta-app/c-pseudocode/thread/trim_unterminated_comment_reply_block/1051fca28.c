// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread::trim_unterminated_comment_reply_block
// Address: 0x1051fca28; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned long __RNvCsd3o7nXBhynO_6thread37trim_unterminated_comment_reply_block(unsigned long a0,unsigned long a1)
{
  long *v1; // x10
  unsigned char v2; // w27
  char v3 [8]; // stack - 0x280 | w8
  unsigned long v4; // d0 | stack - 0x138 | stack - 0x380
  char v5 [8]; // stack - 0x300
  long v6; // stack - 0xa0 | x25 | x26
  char v7 [29]; // stack - 0x7d
  long v8; // stack - 0xb8 | x8
  long v9; // x8
  long *v10; // x10 | x11
  long v11; // stack - 0x388 | x0 | x11
  unsigned long v12; // stack - 0x98 | x1 | x19 | x23
  unsigned long *v13; // x20 | x22
  long v14; // x1 | x24
  long v15; // stack - 0xa0 | x26
  unsigned long v16; // x28
  unsigned __int128 v17; // x1:x0
  unsigned __int128 v18; // x1:x0
  unsigned long v19; // q0 | stack - 0x130 | stack - 0x378
  unsigned long v20; // d1 | stack - 0x128 | stack - 0x370
  unsigned long v21; // q1 | stack - 0x120 | stack - 0x368
  unsigned long v22; // d0 | stack - 0x118 | stack - 0x360
  unsigned long v23; // q0 | stack - 0x110 | stack - 0x358
  unsigned long v24; // d1 | stack - 0x108 | stack - 0x350
  unsigned long v25; // q1 | stack - 0x100 | stack - 0x348
  unsigned long v26; // d0 | stack - 0x340 | stack - 0xf8
  unsigned long v27; // q0 | stack - 0x338 | stack - 0xf0
  unsigned long v28; // d1 | stack - 0x330 | stack - 0xe8
  unsigned long v29; // q1 | stack - 0x328 | stack - 0xe0
  unsigned long v30; // d0 | stack - 0x320 | stack - 0xd8
  unsigned long v31; // q0 | stack - 0x318 | stack - 0xd0
  unsigned long v32; // d1 | stack - 0x310 | stack - 0xc8
  unsigned long v33; // q1 | stack - 0x308 | stack - 0xc0
  unsigned long v34; // q0 | stack - 0x230 | stack - 0x2f8
  unsigned long v35; // d1 | stack - 0x228 | stack - 0x2f0
  unsigned long v36; // q1 | stack - 0x220 | stack - 0x2e8
  char v37 [16]; // q0 | stack - 0x218 | stack - 0x2e0
  char v38 [16]; // q1 | stack - 0x208 | stack - 0x2d0
  unsigned long v39; // d0 | stack - 0x1f8 | stack - 0x2c0
  unsigned long v40; // q0 | stack - 0x1f0 | stack - 0x2b8
  unsigned long v41; // d1 | stack - 0x1e8 | stack - 0x2b0
  unsigned long v42; // q1 | stack - 0x1e0 | stack - 0x2a8
  unsigned long v43; // d0 | stack - 0x1d8 | stack - 0x2a0
  unsigned long v44; // q0 | stack - 0x1d0 | stack - 0x298
  unsigned long v45; // d1 | stack - 0x1c8 | stack - 0x290
  unsigned long v46; // q1 | stack - 0x1c0 | stack - 0x288
  long v47; // stack - 0x278 | x8
  unsigned long v48; // stack - 0x270 | x1
  unsigned long v49; // stack - 0x268 | x2
  unsigned long v50; // stack - 0x260 | x0
  char v51; // stack - 0x238 | w8
  unsigned long v52; // q0 | stack - 0x230
  unsigned long v53; // d1 | stack - 0x228
  unsigned long v54; // q1 | stack - 0x220
  char v55 [16]; // q0 | stack - 0x218
  char v56 [16]; // q1 | stack - 0x208
  unsigned long v57; // d0 | stack - 0x1f8
  unsigned long v58; // q0 | stack - 0x1f0
  unsigned long v59; // d1 | stack - 0x1e8
  unsigned long v60; // q1 | stack - 0x1e0
  unsigned long v61; // d0 | stack - 0x1d8
  unsigned long v62; // q0 | stack - 0x1d0
  unsigned long v63; // d1 | stack - 0x1c8
  unsigned long v64; // q1 | stack - 0x1c0
  unsigned long v65; // d0 | stack - 0x138
  unsigned long v66; // q0 | stack - 0x130
  unsigned long v67; // d1 | stack - 0x128
  unsigned long v68; // q1 | stack - 0x120
  unsigned long v69; // d0 | stack - 0x118
  unsigned long v70; // q0 | stack - 0x110
  unsigned long v71; // d1 | stack - 0x108
  unsigned long v72; // q1 | stack - 0x100
  unsigned long v73; // d0 | stack - 0xf8
  unsigned long v74; // q0 | stack - 0xf0
  unsigned long v75; // d1 | stack - 0xe8
  unsigned long v76; // q1 | stack - 0xe0
  unsigned long v77; // d0 | stack - 0xd8
  unsigned long v78; // q0 | stack - 0xd0
  unsigned long v79; // d1 | stack - 0xc8
  unsigned long v80; // q1 | stack - 0xc0
  unsigned long v81; // stack - 0xb0
  unsigned long v82; // stack - 0x388 | stack - 0x98 | x0 | x1 | x11 | x21 | x23
  long v83; // stack - 0x90 | x9
  unsigned long v84; // stack - 0x88
  
  __RNvNtCsd3o7nXBhynO_6thread10generation24current_generation_state(v3);
  if (v3[0] != '\x01') {
    if (v3[0] == '\a') {
      (**(void **)(v47 + 0x20))(v50,v48,v49);
      return 0;
    }
    return 0;
  }
  if (v51 == '\xff')
    return 0;
  v26 = v73;
  v27 = v74;
  v28 = v75;
  v29 = v76;
  v30 = v77;
  v31 = v78;
  v32 = v79;
  v33 = v80;
  v4 = v65;
  v19 = v66;
  v20 = v67;
  v21 = v68;
  v22 = v69;
  v23 = v70;
  v24 = v71;
  v25 = v72;
  v39 = v57;
  v40 = v58;
  v41 = v59;
  v42 = v60;
  v43 = v61;
  v44 = v62;
  v45 = v63;
  v46 = v64;
  v34 = v52;
  v35 = v53;
  v36 = v54;
  memcpy(&v37,&v55,0x10);
  memcpy(&v38,&v56,0x10);
  __RNvMsE_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Buffer11as_snapshot(v3,a0,a1);
  v17 = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot14resolve_anchor(v3,&v4);
  if (SUB168(v17,0) != 1) {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb6client14BufferSnapshotECsd3o7nXBhynO_6thread(v3); // return-dupe
    return 0;
  }
  v18 = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot14resolve_anchor(v3,v5);
  v12 = SUB168(v18,8);
  if ((SUB168(v18,0) != 1) || (v12 <= SUB168(v17,8))) {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb6client14BufferSnapshotECsd3o7nXBhynO_6thread(v3);
    return 0;
  }
  __RNvNtCsd3o7nXBhynO_6thread13comment_reply25scan_comment_reply_blocks(&v6,v3,SUB168(v17,8),v12);
  v9 = v83 * 0x50;
  v1 = (long *)(v82 + v9);
  v10 = v1; // branch-flip
  if (v83) {
    v10 = (long *)(v82 + v9 + -0x50);
    v14 = *v10;
    if (v14 == -1) goto label_1051fcbb8;
    v11 = v1[-9];
    v15 = v1[-7];
    v2 = *(unsigned char *)&v1[-1];
    if (v83 != 1) {
      v16 = (unsigned long)(v9 - 0x50U) / 0x50;
      v13 = (unsigned long *)(v82 + 8);
      do {
        if (v13[-1])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v13,v13[-1] * 0x18,8);
        v13 = &v13[10];
        v16 -= 1;
      } while (v16);
    }
    if (v6)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v82,v6 * 0x50,8);
    if (!(v2 & 1)) {
      v83 = 1;
      v84 = 0;
      v6 = v15;
      v82 = v12;
      __RNvMs4_NtCs3D23YHuNlAj_7deltadb6clientNtNtB7_15replica_context14ReplicaContext8actor_id(v7,a1);
      __RINvMsE_NtCs3D23YHuNlAj_7deltadb6clientNtB6_6Buffer13edit_as_actorReATINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEB12_Ej1_ECsd3o7nXBhynO_6thread(&v8,a0,v7,&v6,a1);
      if (v8)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v81,v8 << 4,8);
      if (v14)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v14 * 0x18,8);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb6client14BufferSnapshotECsd3o7nXBhynO_6thread(v3);
      return 1;
    }
    if (!v14) {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb6client14BufferSnapshotECsd3o7nXBhynO_6thread(v3);
      return 0;
    }
    v14 *= 0x18;
    v82 = v11;
  }
  else {
label_1051fcbb8:
    if ((long)v10 - v82) {
      v12 = ((long)v10 - v82) / 0x50;
      v13 = (unsigned long *)(v82 + 8);
      do {
        if (v13[-1])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v13,v13[-1] * 0x18,8);
        v13 = &v13[10];
        v12 -= 1;
      } while (v12);
    }
    if (!v6) {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb6client14BufferSnapshotECsd3o7nXBhynO_6thread(v3);
      return 0;
    }
    v14 = v6 * 0x50;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v82,v14,8);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb6client14BufferSnapshotECsd3o7nXBhynO_6thread(v3);
  return 0;
}
