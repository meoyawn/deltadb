// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread::insert_composer_draft
// Address: 0x1051fb134; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCsd3o7nXBhynO_6thread21insert_composer_draft(char *a0,long a1,char (*a2)[16],long *a3,unsigned long a4,unsigned long a5,unsigned long a6,unsigned long a7) // return-dupe x3
{
  long *v1; // stack - 0x10e0 | stack - 0x818 | x2 | x21
  unsigned long v2; // stack - 0x920 | w8
  long v3 [14]; // stack - 0x10d0 | x8
  unsigned long v4; // d0 | stack - 0x1f0
  unsigned long v5; // d0 | stack - 0x1f0 | stack - 0x9a0
  long v6; // tmp_ldxn | x8
  unsigned long v7; // stack - 0x10d8 | stack - 0x810 | x23 | x3
  unsigned long v8; // stack - 0x1060
  unsigned long v9; // d0 | stack - 0xf40
  unsigned long v10; // q0 | stack - 0xf38
  unsigned long v11; // d1 | stack - 0xf30
  unsigned long v12; // q1 | stack - 0xf28
  unsigned long v13; // d0 | stack - 0xf20
  unsigned long v14; // q0 | stack - 0xf18
  unsigned long v15; // d1 | stack - 0xf10
  unsigned long v16; // q1 | stack - 0xf08
  unsigned long v17; // d0 | stack - 0xf00
  unsigned long v18; // q0 | stack - 0xef8
  unsigned long v19; // d1 | stack - 0xef0
  unsigned long v20; // q1 | stack - 0xee8
  unsigned long v21; // d0 | stack - 0xee0
  unsigned long v22; // q0 | stack - 0xed8
  unsigned long v23; // d1 | stack - 0xed0
  unsigned long v24; // q1 | stack - 0xec8
  unsigned long v25; // d0 | stack - 0xec0
  unsigned long v26; // q0 | stack - 0xeb8
  unsigned long v27; // d1 | stack - 0xeb0
  unsigned long v28; // q1 | stack - 0xea8
  unsigned long v29; // d0 | stack - 0xea0
  unsigned long v30; // q0 | stack - 0xe98
  unsigned long v31; // d1 | stack - 0xe90
  unsigned long v32; // q1 | stack - 0xe88
  unsigned long v33; // d0 | stack - 0xe80
  unsigned long v34; // q0 | stack - 0xe78
  unsigned long v35; // d1 | stack - 0xe70
  unsigned long v36; // q1 | stack - 0xe68
  unsigned long v37; // d0 | stack - 0xe60
  unsigned long v38; // q0 | stack - 0xe58
  unsigned long v39; // d1 | stack - 0xe50
  unsigned long v40; // q1 | stack - 0xe48
  unsigned long v41; // q0 | stack - 0x1e8 | stack - 0x998
  unsigned long v42; // d1 | stack - 0x1e0 | stack - 0x990
  unsigned long v43; // q1 | stack - 0x1d8 | stack - 0x988
  unsigned long v44; // d0 | stack - 0x1d0 | stack - 0x980
  unsigned long v45; // q0 | stack - 0x1c8 | stack - 0x978
  char v46 [16]; // q1 | stack - 0x1c0 | stack - 0x970
  unsigned long v47; // d0 | stack - 0x1b0 | stack - 0x960
  unsigned long v48; // q0 | stack - 0x1a8 | stack - 0x958
  unsigned long v49; // d1 | stack - 0x1a0 | stack - 0x950
  unsigned long v50; // q1 | stack - 0x198 | stack - 0x948
  unsigned long v51; // d0 | stack - 0x190 | stack - 0x940
  unsigned long v52; // q0 | stack - 0x188 | stack - 0x938
  unsigned long v53; // d1 | stack - 0x180 | stack - 0x930
  unsigned long v54; // q1 | stack - 0x178 | stack - 0x928
  unsigned long v55; // d0 | stack - 0x918 | stack - 0xf40
  unsigned long v56; // q0 | stack - 0x910 | stack - 0xf38
  unsigned long v57; // d1 | stack - 0x908 | stack - 0xf30
  unsigned long v58; // q1 | stack - 0x900 | stack - 0xf28
  unsigned long v59; // d0 | stack - 0x8f8 | stack - 0xf20
  unsigned long v60; // q0 | stack - 0x8f0 | stack - 0xf18
  unsigned long v61; // d1 | stack - 0x8e8 | stack - 0xf10
  unsigned long v62; // q1 | stack - 0x8e0 | stack - 0xf08
  unsigned long v63; // d0 | stack - 0x8d8 | stack - 0xf00
  unsigned long v64; // q0 | stack - 0x8d0 | stack - 0xef8
  unsigned long v65; // d1 | stack - 0x8c8 | stack - 0xef0
  unsigned long v66; // q1 | stack - 0x8c0 | stack - 0xee8
  unsigned long v67; // d0 | stack - 0x8b8 | stack - 0xee0
  unsigned long v68; // q0 | stack - 0x8b0 | stack - 0xed8
  unsigned long v69; // d1 | stack - 0x8a8 | stack - 0xed0
  unsigned long v70; // q1 | stack - 0x8a0 | stack - 0xec8
  unsigned long v71; // d0 | stack - 0x898 | stack - 0xec0
  unsigned long v72; // q0 | stack - 0x890 | stack - 0xeb8
  unsigned long v73; // d1 | stack - 0x888 | stack - 0xeb0
  unsigned long v74; // q1 | stack - 0x880 | stack - 0xea8
  unsigned long v75; // d0 | stack - 0x878 | stack - 0xea0
  unsigned long v76; // q0 | stack - 0x870 | stack - 0xe98
  unsigned long v77; // d1 | stack - 0x868 | stack - 0xe90
  unsigned long v78; // q1 | stack - 0x860 | stack - 0xe88
  unsigned long v79; // d0 | stack - 0x858 | stack - 0xe80
  unsigned long v80; // q0 | stack - 0x850 | stack - 0xe78
  unsigned long v81; // d1 | stack - 0x848 | stack - 0xe70
  unsigned long v82; // q1 | stack - 0x840 | stack - 0xe68
  unsigned long v83; // d0 | stack - 0x838 | stack - 0xe60
  unsigned long v84; // q0 | stack - 0x830 | stack - 0xe58
  unsigned long v85; // d1 | stack - 0x828 | stack - 0xe50
  unsigned long v86; // q1 | stack - 0x820 | stack - 0xe48
  long *v87; // stack - 0x10e0 | stack - 0x818 | x2 | x21
  unsigned long v88; // stack - 0x10d8 | stack - 0x810 | x23 | x3
  char v89 [13]; // stack - 0x808
  undefined3 v90; // stack - 0x7fb
  undefined5 v91; // stack - 0x7f8
  unsigned long v92; // q0 | stack - 0x1e8
  unsigned long v93; // d1 | stack - 0x1e0
  unsigned long v94; // q1 | stack - 0x1d8
  unsigned long v95; // d0 | stack - 0x1d0
  unsigned long v96; // q0 | stack - 0x1c8
  char v97 [16]; // q1 | stack - 0x1c0
  unsigned long v98; // d0 | stack - 0x1b0
  unsigned long v99; // q0 | stack - 0x1a8
  unsigned long v100; // d1 | stack - 0x1a0
  unsigned long v101; // q1 | stack - 0x198
  unsigned long v102; // d0 | stack - 0x190
  unsigned long v103; // q0 | stack - 0x188
  unsigned long v104; // d1 | stack - 0x180
  unsigned long v105; // q1 | stack - 0x178
  
  v8 = 0;
  v1 = a3;
  v7 = a4;
  __RNvCsd3o7nXBhynO_6thread28insert_enclosed_message_text(&v2,a1,a5,a6,a7);
  if ((char)v2 != '\xff') {
    memcpy(v3,&v2,0x290);
    memcpy(&v4,v3,400);
    v79 = v33;
    v80 = v34;
    v81 = v35;
    v82 = v36;
    v83 = v37;
    v84 = v38;
    v85 = v39;
    v86 = v40;
    v71 = v25;
    v72 = v26;
    v73 = v27;
    v74 = v28;
    v75 = v29;
    v76 = v30;
    v77 = v31;
    v78 = v32;
    v63 = v17;
    v64 = v18;
    v65 = v19;
    v66 = v20;
    v67 = v21;
    v68 = v22;
    v69 = v23;
    v70 = v24;
    v55 = v9;
    v56 = v10;
    v57 = v11;
    v58 = v12;
    v59 = v13;
    v60 = v14;
    v61 = v15;
    v62 = v16;
    v47 = v98;
    v48 = v99;
    v49 = v100;
    v50 = v101;
    v51 = v102;
    v52 = v103;
    v53 = v104;
    v54 = v105;
    v5 = v4;
    v41 = v92;
    v42 = v93;
    v43 = v94;
    v44 = v95;
    v45 = v96;
    memcpy(&v46,&v97,0x10);
    v91 = (undefined5)((unsigned long)*(unsigned long *)((long)*a2 + 0xd) >> 0x18);
    v90 = SUB163(*a2,0xd);
    v89._0_13_ = SUB1613(*a2,0);
    v2 = 0x1c;
    v87 = a3;
    v88 = a4;
    __RNvMsF_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_10OrderedMapNtNtB9_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB1C_16transcript_index17TranscriptSummaryE6insertB1C_(v3,a1 + 0x50,&v5,&v2,a7);
    if (v3[0] != -1)
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentEBF_(v3);
    memcpy(a0,&v4,400);
    return;
  }
  *a0 = 0xff;
  if (!a3)
    return;
  v6 = *a3;
  *a3 = v6 + -1;
  LORelease();
  if (v6 != 1)
    return;
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&v1);
  return;
}
