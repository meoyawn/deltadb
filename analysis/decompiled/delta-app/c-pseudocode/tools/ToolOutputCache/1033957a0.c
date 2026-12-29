// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <tools::ToolOutputCache>::artifact
// Address: 0x1033957a0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs7_CsjRfj4QlNGuc_5toolsNtB5_15ToolOutputCache8artifact(unsigned long *a0,unsigned long a1,struct_124 *a2)
{
  long *v1; // d0 | stack - 0x320 | stack - 0xf0 | x8
  long v2; // q0 | stack - 0x318 | stack - 0xe8
  char v3 [16]; // q0 | q1 | stack - 0x300 | stack - 0xd0
  char v4 [16]; // q0 | q1 | stack - 0x2f0 | stack - 0xc0
  unsigned long v5; // d0 | d2 | stack - 0x2e0 | stack - 0xb0
  unsigned long v6; // q0 | q2 | stack - 0x2d8 | stack - 0xa8
  unsigned long v7; // d1 | d2 | stack - 0x2c0 | stack - 0x90
  unsigned long v8; // q1 | q2 | stack - 0x2b8 | stack - 0x88
  unsigned long v9; // d0 | stack - 0x2b0 | stack - 0x80
  unsigned long v10; // q0 | stack - 0x2a8 | stack - 0x78
  unsigned long v11; // d0 | d1 | stack - 0x2a0 | stack - 0x70
  unsigned long v12; // q0 | q1 | stack - 0x298 | stack - 0x68
  unsigned long v13; // d1 | d2 | stack - 0x290 | stack - 0x60
  unsigned long v14; // q1 | q2 | stack - 0x288 | stack - 0x58
  unsigned long v15; // stack - 0x280 | stack - 0x50 | x8 | x9
  long *v16; // stack - 0xf8 | x22
  char v17; // stack - 0x1c0 | w9
  long *v18; // stack - 0x1a8 | stack - 0xf8 | x22
  long *v19; // d0 | stack - 0x270 | stack - 0xf0 | x8
  long v20; // tmp_ldxn | x8 | x9
  long *v21; // stack - 0x1b8 | x10
  char v22 [16]; // q0 | stack - 0x1bf
  unsigned long v23; // d1 | stack - 0x310
  unsigned long v24; // q1 | stack - 0x308
  unsigned long v25; // d2 | stack - 0x300
  unsigned long v26; // q2 | stack - 0x2f8
  unsigned long v27; // d0 | stack - 0x2f0
  unsigned long v28; // q0 | stack - 0x2e8
  unsigned long v29; // d1 | d3 | stack - 0x2d0
  unsigned long v30; // q1 | q3 | stack - 0x2c8
  long v31; // q0 | stack - 0x268 | stack - 0xe8 | x8
  char v32 [16]; // q2 | stack - 0x260 | stack - 0xe0
  char v33 [16]; // q0 | stack - 0x250 | stack - 0xd0
  char v34 [16]; // q1 | stack - 0x240 | stack - 0xc0
  unsigned long v35; // d2 | stack - 0x230 | stack - 0xb0
  unsigned long v36; // q2 | stack - 0x228 | stack - 0xa8
  char v37 [16]; // q3 | stack - 0x220 | stack - 0xa0
  unsigned long v38; // d2 | stack - 0x210 | stack - 0x90
  unsigned long v39; // q2 | stack - 0x208 | stack - 0x88
  unsigned long v40; // d0 | stack - 0x200 | stack - 0x80
  unsigned long v41; // q0 | stack - 0x1f8 | stack - 0x78
  unsigned long v42; // d1 | stack - 0x1f0 | stack - 0x70
  unsigned long v43; // q1 | stack - 0x1e8 | stack - 0x68
  unsigned long v44; // d2 | stack - 0x1e0 | stack - 0x60
  unsigned long v45; // q2 | stack - 0x1d8 | stack - 0x58
  unsigned long v46; // d1 | stack - 0x1d0 | stack - 0x50
  unsigned long v47; // q1 | stack - 0x1c8 | stack - 0x48
  undefined7 v48; // stack - 0x1bf
  long *v49; // stack - 0x1b8 | x10
  char v50; // stack - 0x1b0
  undefined7 v51; // stack - 0x1af
  long *v52; // d0 | stack - 0x1a0 | stack - 0x320 | stack - 0xf0 | x8
  long v53; // q0 | stack - 0x198 | stack - 0x318 | stack - 0xe8
  unsigned long v54; // d1 | stack - 0x190 | stack - 0x310
  unsigned long v55; // q1 | stack - 0x188 | stack - 0x308
  char v56 [16]; // q0 | q1 | stack - 0x180 | stack - 0x300 | stack - 0xd0
  char v57 [16]; // q0 | q1 | stack - 0x170 | stack - 0x2f0 | stack - 0xc0
  unsigned long v58; // d0 | d2 | stack - 0x160 | stack - 0x2e0 | stack - 0xb0
  unsigned long v59; // q0 | q2 | stack - 0x158 | stack - 0x2d8 | stack - 0xa8
  unsigned long v60; // d1 | d3 | stack - 0x150 | stack - 0x2d0
  unsigned long v61; // q1 | q3 | stack - 0x148 | stack - 0x2c8
  unsigned long v62; // d1 | d2 | stack - 0x140 | stack - 0x2c0 | stack - 0x90
  unsigned long v63; // q1 | q2 | stack - 0x138 | stack - 0x2b8 | stack - 0x88
  unsigned long v64; // d0 | stack - 0x130 | stack - 0x2b0 | stack - 0x80
  unsigned long v65; // q0 | stack - 0x128 | stack - 0x2a8 | stack - 0x78
  unsigned long v66; // d0 | d1 | stack - 0x120 | stack - 0x2a0 | stack - 0x70
  unsigned long v67; // q0 | q1 | stack - 0x118 | stack - 0x298 | stack - 0x68
  unsigned long v68; // d1 | d2 | stack - 0x110 | stack - 0x290 | stack - 0x60
  unsigned long v69; // q1 | q2 | stack - 0x108 | stack - 0x288 | stack - 0x58
  unsigned long v70; // stack - 0x100 | stack - 0x280 | stack - 0x50 | x8 | x9
  long *v71; // d0 | stack - 0x270 | stack - 0x320 | stack - 0xf0 | x8
  long v72; // q0 | stack - 0x268 | stack - 0x318 | stack - 0xe8 | x8
  char v73 [16]; // q2 | stack - 0x310 | stack - 0xe0
  char v74 [16]; // q0 | q1 | stack - 0x300 | stack - 0xd0
  char v75 [16]; // q0 | q1 | stack - 0x2f0 | stack - 0xc0
  unsigned long v76; // d0 | d2 | stack - 0x2e0 | stack - 0xb0
  unsigned long v77; // q0 | q2 | stack - 0x2d8 | stack - 0xa8
  char v78 [16]; // q3 | stack - 0x2d0 | stack - 0xa0
  unsigned long v79; // d1 | d2 | stack - 0x2c0 | stack - 0x90
  unsigned long v80; // q1 | q2 | stack - 0x2b8 | stack - 0x88
  unsigned long v81; // d0 | stack - 0x2b0 | stack - 0x80
  unsigned long v82; // q0 | stack - 0x2a8 | stack - 0x78
  unsigned long v83; // d0 | d1 | stack - 0x2a0 | stack - 0x70
  unsigned long v84; // q0 | q1 | stack - 0x298 | stack - 0x68
  unsigned long v85; // d1 | d2 | stack - 0x290 | stack - 0x60
  unsigned long v86; // q1 | q2 | stack - 0x288 | stack - 0x58
  unsigned long v87; // d1 | stack - 0x280 | stack - 0x50 | x8 | x9
  unsigned long v88; // q1 | stack - 0x48
  
  __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCsjRfj4QlNGuc_5tools18ToolOutputCacheKeyTINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCsd3o7nXBhynO_6thread11tool_output18ToolOutputArtifactENtB25_16ToolOutputOriginEE12shift_removeBO_EBQ_(&v16);
  v1 = v71;
  if (v71 == (long *)0xffffffffffffffff) {
    a0[1] = 0xffffffffffffffff;
    return;
  }
  v15 = v87;
  v14 = v86;
  v13 = v85;
  v12 = v84;
  v11 = v83;
  v10 = v82;
  v9 = v81;
  v8 = v80;
  v7 = v79;
  v6 = v77;
  v5 = v76;
  memcpy(&v4,&v75,0x10);
  memcpy(&v3,&v74,0x10);
  v2 = v72;
  if (a2->field_0x0 & 1) { // branch-flip
    v22 = *(char (*)[16])a2->field_0x1;
    v50 = SUB161(v22,0xf);
    v49 = SUB168(v22,7);
    v48 = SUB167(v22,0);
    v17 = 1;
  }
  else {
    v21 = a2->field_0x8;
    v20 = *v21;
    *v21 = v20 + 1;
    if (v20 < 0) {
      (*(void *)SoftwareBreakpoint(1,0x1033959a4))(); // jump-as-call, return-dupe
      return;
    }
    v17 = 0;
    v51 = (undefined7)((unsigned long)a2->field_0x10 >> 8);
    v50 = (char)a2->field_0x10;
    v49 = v21;
  }
  v20 = *v16;
  *v16 = v20 + 1;
  if (0 <= v20) {
    v66 = v83;
    v67 = v84;
    v68 = v85;
    v69 = v86;
    v18 = v16;
    v70 = v87;
    v29 = SUB168(*(unsigned __int128 *)v78,0);
    v30 = SUB168(*(unsigned __int128 *)v78,8);
    v58 = v76;
    v59 = v77;
    v60 = v29;
    v61 = v30;
    v62 = v79;
    v63 = v80;
    v64 = v81;
    v65 = v82;
    v23 = SUB168(*(unsigned __int128 *)v73,0);
    v24 = SUB168(*(unsigned __int128 *)v73,8);
    v52 = v71;
    v53 = v72;
    v54 = v23;
    v55 = v24;
    memcpy(&v56,&v74,0x10);
    memcpy(&v57,&v75,0x10);
    __RNvMs2_NtCsdUSM20XaA0S_8indexmap3mapINtB5_8IndexMapNtCsjRfj4QlNGuc_5tools18ToolOutputCacheKeyTINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCsd3o7nXBhynO_6thread11tool_output18ToolOutputArtifactENtB24_16ToolOutputOriginEE11insert_fullBP_(&v16,a1,&v17,&v18);
    v42 = v83;
    v43 = v84;
    v44 = v85;
    v45 = v86;
    v46 = v87;
    v47 = v88;
    v35 = v76;
    v36 = v77;
    memcpy(&v37,&v78,0x10);
    v38 = v79;
    v39 = v80;
    v40 = v81;
    v41 = v82;
    v19 = v71;
    v31 = v72;
    memcpy(&v32,&v73,0x10);
    memcpy(&v33,&v74,0x10);
    memcpy(&v34,&v75,0x10);
    if (v72 != -1) {
      v20 = *v71;
      *v71 = v20 + -1;
      LORelease();
      if (v20 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsd3o7nXBhynO_6thread11tool_output18ToolOutputArtifactE9drop_slowCsjRfj4QlNGuc_5tools(&v19);
      }
    }
    a0[0xf] = v9;
    a0[0x10] = v10;
    a0[0x11] = v11;
    a0[0x12] = v12;
    a0[0x13] = v13;
    a0[0x14] = v14;
    v25 = SUB168(v3,0);
    v26 = SUB168(v3,8);
    v27 = SUB168(v4,0);
    v28 = SUB168(v4,8);
    a0[7] = v27;
    a0[8] = v28;
    a0[9] = v5;
    a0[10] = v6;
    a0[0xb] = v29;
    a0[0xc] = v30;
    a0[0xd] = v7;
    a0[0xe] = v8;
    a0[1] = (unsigned long)v1;
    a0[2] = v2;
    a0[3] = v23;
    a0[4] = v24;
    *a0 = (unsigned long)v16;
    a0[0x15] = v15;
    a0[5] = v25;
    a0[6] = v26;
    return;
  }
  (*(void *)SoftwareBreakpoint(1,0x1033959a4))();
  return;
}
