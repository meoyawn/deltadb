// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::thread_context_menu_entries
// Address: 0x1025feac0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCs8IpwkmZUuEM_11thread_view27thread_context_menu_entries(long *a0,unsigned long a1,unsigned long a2,unsigned long a3,int a4,unsigned long a5,void *a6,unsigned long a7,void *a8,unsigned long a9)
{
  char *v1; // x0 | x8 | x9
  char v2 [16]; // d1 | q1 | stack - 0x157 | stack - 0x15f | stack - 0x268 | stack - 0x270
  char v3 [16]; // q0 | q1 | q8 | stack - 0x1de | stack - 0x1df | stack - 0x1e8
  char v4 [16]; // q0 | stack - 0x187 | stack - 0x188 | stack - 0x18f | stack - 0x190
  char v5 [16]; // q0 | stack - 0x187 | stack - 0x188 | stack - 0x18f | stack - 0x190 | stack - 0x1c0
  char v6 [16]; // q0 | stack - 0x187 | stack - 0x188 | stack - 0x18f | stack - 0x190
  long v7; // x27
  char v8 [16]; // d0 | q0 | stack - 0x160 | stack - 0x168 | stack - 0x16f | stack - 0x280
  char v9 [16]; // q0 | stack - 0x118 | stack - 0x11f | stack - 0x120
  char v10 [16]; // q1 | stack - 0x105 | stack - 0x106 | stack - 0x108 | stack - 0x110
  unsigned long v11; // stack + 0x0 | x23
  unsigned char v12; // stack - 0x190 | w19
  unsigned long v13; // d0 | stack - 0x218
  long v14; // d0 | stack - 0x1d8 | x8
  char v15; // stack - 0x160
  char v16; // stack - 0x120
  unsigned long v17; // x0 | x21 | x27
  unsigned long *v18; // stack - 0x1d0 | x0 | x8
  struct_120 *v19; // x0 | x26
  unsigned long v20; // q0 | x0 | x1 | x24
  unsigned long v21; // d1 | x0 | x25
  long v22; // x1
  long v23; // stack - 0x1c8 | x1 | x19 | x22 | x26 | x28
  void *v24; // pc | x8
  int v25; // w19
  unsigned char *v26; // x19
  unsigned char v27; // w27
  unsigned __int128 v28; // q0 | q8
  unsigned long v29; // q1
  unsigned long v30; // d0 | stack - 0x2a0
  unsigned long v31; // q0 | stack - 0x298
  unsigned long v32; // d1 | stack - 0x290
  unsigned long v33; // q1 | stack - 0x288
  unsigned long v34; // d1 | stack - 0x15f | stack - 0x270
  unsigned long v35; // q1 | stack - 0x157 | stack - 0x268
  unsigned long v36; // d0 | stack - 0x260
  unsigned long v37; // q0 | stack - 0x258
  unsigned long v38; // d1 | stack - 0x250
  unsigned long v39; // q1 | stack - 0x248
  unsigned long v40; // d0 | stack - 0x240
  undefined7 v41; // stack - 0x127 | stack - 0x238
  char v42; // stack - 0x120 | stack - 0x231
  undefined7 v43; // stack - 0x11f | stack - 0x230
  unsigned long v44; // q0 | stack - 0x118 | stack - 0x229
  unsigned long v45; // q0 | stack - 0x210
  unsigned long v46; // d1 | stack - 0x208
  unsigned long v47; // q1 | stack - 0x200
  char v48 [16]; // q0 | stack - 0x1f8
  undefined9 v49; // stack - 0x1e8
  unsigned char v50; // stack - 0x1df
  undefined6 v51; // stack - 0x1de
  unsigned long *v52; // q0 | stack - 0x1d0 | x0 | x8
  long v53; // stack - 0x1c8 | x1 | x19 | x22 | x26 | x8
  unsigned long v54; // stack - 0x1b0 | x8 | x9
  undefined7 v55; // stack - 0x18f
  char v56; // stack - 0x188
  undefined7 v57; // stack - 0x187
  char v58; // stack - 0x180
  undefined7 v59; // stack - 0x17f
  char v60; // stack - 0x178
  undefined7 v61; // stack - 0x177
  char v62; // stack - 0x170
  undefined7 v63; // stack - 0x16f
  unsigned long v64; // stack - 0x168
  unsigned long v65; // d1 | stack - 0x15f
  unsigned long v66; // q1 | stack - 0x157
  undefined7 v67; // stack - 0x14f
  char v68; // stack - 0x148
  char v69; // stack - 0x147
  char v70; // stack - 0x146
  undefined5 v71; // stack - 0x145
  char v72; // stack - 0x140
  undefined7 v73; // stack - 0x13f
  char v74; // stack - 0x138
  undefined7 v75; // stack - 0x137
  char v76; // stack - 0x130
  undefined7 v77; // stack - 0x12f
  char v78; // stack - 0x128
  undefined7 v79; // stack - 0x127
  undefined7 v80; // stack - 0x11f
  unsigned long v81; // q0 | stack - 0x118
  unsigned long v82; // stack - 0x110
  unsigned short v83; // stack - 0x108
  char v84; // stack - 0x106
  undefined5 v85; // stack - 0x105
  
  v11 = a9;
  if ((a2 != 1) || (!__RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread31can_revert_to_transcript_offset(a1,a3)))
    v26 = (unsigned char *)0xff;
  else {
    __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread13create_anchor(&v12,a1,a3,0);
    v26 = (unsigned char *)(unsigned long)v12;
    if (v12 != 0xff) {
      v36 = CONCAT17(v68,v67);
      v37 = CONCAT17(v72,CONCAT52(v71,CONCAT11(v70,v69)));
      v38 = CONCAT17(v74,v73);
      v39 = CONCAT17(v76,v75);
      v40 = CONCAT17(v78,v77);
      v41 = v79;
      v43 = v80;
      v42 = v16;
      v44 = v81;
      v30 = CONCAT17(v56,v55);
      v31 = CONCAT17(v58,v57);
      v32 = CONCAT17(v60,v59);
      v33 = CONCAT17(v62,v61);
      *(unsigned long *)&v8[7] = v64;
      memcpy(&v8,&v63,7);
      v8[0xf] = v15;
      v34 = v65;
      v35 = v66;
    }
  }
  v17 = (*((void **)a6)[7])(a5,v11);
  __RNvMs3_CsjU9zNRQX3kr_7editor6NtB5_16ContextMenuEntry7comment(&v13);
  v25 = (int)v26;
  v50 = 0;
  if (v25 == 0xff)
    v50 = (unsigned char)v17 ^ 1;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v18 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x40,8);
  if (v18) { // branch-flip
    *v18 = v13;
    v18[1] = v45;
    v18[2] = v46;
    v18[3] = v47;
    v3[9] = v50;
    memcpy(&v3,&v49,9);
    memcpy(&v3[10],&v51,6);
    *(char (*)[16])&v18[4] = *(unsigned __int128 *)v48;
    *(char (*)[16])&v18[6] = *(unsigned __int128 *)v3;
    v14 = 1;
    v52 = v18;
    v53 = 1;
    if (v17 & 1) {
      __RNvMs7_NtCsd3o7nXBhynO_6thread10subthreadsNtB7_6Thread7root_id(v5,a1);
      (*((void **)a8)[3])(&v12,a7,v5,v11);
      v23 = CONCAT71(v55,v12);
      v7 = CONCAT71(v57,v56);
      __RNvMs7_NtCsd3o7nXBhynO_6thread10subthreadsNtB7_6Thread6parent(&v12,a1);
      if (CONCAT71(v55,v12) != -1) { // branch-flip
        if (CONCAT71(v55,v12) == 3)
          (**(void **)(CONCAT71(v57,v56) + 0x20))(CONCAT71(v63,v62),CONCAT71(v59,v58),CONCAT71(v61,v60));
        if (v23 || v7) { // branch-flip
          v24 = ((void **)a8)[6];
          v27 = (*v24)(a7,v5,v11) ^ 1;
        }
        else {
          v27 = 1;
        }
      }
      else {
        v27 = 0;
      }
      v1 = "Copy Link to SelectionRevert Conversation to HereThis Agent ResponseThread as ContentThread as JSONhttps://openrouter.ai//keys/";
      if (!a4)
        v1 = "Copy Link to This PositionCopy Link to SelectionRevert Conversation to HereThis Agent ResponseThread as ContentThread as JSONhttps://openrouter.ai//keys/";
      v20 = 0x16;
      if (!a4)
        v20 = 0x1a;
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&v12,v1,v20);
      v23 = v53;
      if (v53 == v14)
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCsjU9zNRQX3kr_7editor616ContextMenuEntryE8grow_oneBO_(&v14);
      v18 = &v52[v23 * 8];
      *v18 = 0;
      v18[2] = 1;
      v18[3] = 0x109635eb8;
      memcpy(&v4[1],&v55,7);
      v4[0] = v12;
      v4[8] = v56;
      memcpy(&v4[9],&v57,7);
      *(char (*)[16])&v18[4] = *(unsigned __int128 *)v4;
      v18[6] = CONCAT71(v59,v58);
      *(char *)&v18[7] = 0;
      ((bool *)v18)[0x39] = v25 == 0xff;
      ((unsigned char *)v18)[0x3a] = v27;
      v53 = v23 + 1;
    }
    if (v25 != 0xff) {
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&v12,"Revert Conversation to HereThis Agent ResponseThread as ContentThread as JSONhttps://openrouter.ai//keys/",0x1b);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v19 = (struct_120 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x80,8);
      if (!v19)
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x80); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      v23 = v53;
      *(unsigned long *)&v19->field_0x1[0x40] = v36;
      *(unsigned long *)&v19->field_0x1[0x48] = v37;
      *(unsigned long *)&v19->field_0x1[0x50] = v38;
      *(unsigned long *)&v19->field_0x1[0x58] = v39;
      *(unsigned long *)&v19->field_0x1[0x60] = v40;
      *(unsigned long *)&v19->field_0x1[0x68] = CONCAT17(v42,v41);
      v19->field_0x70 = CONCAT71(v43,v42);
      v19->field_0x78 = v44;
      *(unsigned long *)v19->field_0x1 = v30;
      *(unsigned long *)&v19->field_0x1[8] = v31;
      *(unsigned long *)&v19->field_0x1[0x10] = v32;
      *(unsigned long *)&v19->field_0x1[0x18] = v33;
      *(unsigned long *)&v2[8] = v35;
      *(unsigned long *)v2 = v34;
      *(unsigned long *)&v19->field_0x1[0x20] = *(unsigned long *)v8;
      *(unsigned long *)&v19->field_0x1[0x28] = *(unsigned long *)&v8[8];
      v19->field_0x0 = (char)v26;
      *(char (*)[16])&v19->field_0x1[0x30] = *(unsigned __int128 *)v2;
      memcpy(&v5[1],&v55,7);
      v5[0] = v12;
      v5[8] = v56;
      memcpy(&v5[9],&v57,7);
      v54 = CONCAT71(v59,v58);
      if (v53 == v14)
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCsjU9zNRQX3kr_7editor616ContextMenuEntryE8grow_oneBO_(&v14);
      v18 = &v52[v23 * 8];
      *v18 = 1;
      v18[1] = 0x109636648;
      v18[2] = (unsigned long)v19;
      v18[3] = 0x109636610;
      *(char (*)[16])&v18[4] = *(unsigned __int128 *)v5;
      v18[6] = v54;
      *(unsigned short *)&v18[7] = 0x100;
      ((char *)v18)[0x3a] = 0;
      v53 = v23 + 1;
    }
    if ((a2 & 1) && (__RNvCs8IpwkmZUuEM_11thread_view30agent_response_range_at_offset(&v12,a1,a3), CONCAT71(v55,v12))) {
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&v12,"This Agent ResponseThread as ContentThread as JSONhttps://openrouter.ai//keys/",0x13);
      v23 = v53;
      if (v53 == v14)
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCsjU9zNRQX3kr_7editor616ContextMenuEntryE8grow_oneBO_(&v14);
      v18 = &v52[v23 * 8];
      *v18 = 0;
      v18[2] = 1;
      v18[3] = 0x109636680;
      memcpy(&v6[1],&v55,7);
      v6[0] = v12;
      v6[8] = v56;
      memcpy(&v6[9],&v57,7);
      *(char (*)[16])&v18[4] = *(unsigned __int128 *)v6;
      v18[6] = CONCAT71(v59,v58);
      *(unsigned short *)&v18[7] = 1;
      ((char *)v18)[0x3a] = 0;
      v53 = v23 + 1;
    }
    v26 = &v12;
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&v15,"Thread as ContentThread as JSONhttps://openrouter.ai//keys/",0x11);
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&v16,"Thread as JSONhttps://openrouter.ai//keys/",0xe);
    v59 = 0;
    v58 = 0;
    v63 = 0;
    v62 = 1;
    v64 = 0x1096366b8;
    v69 = 0;
    v68 = 1;
    v70 = 0;
    v73 = 0;
    v72 = 0;
    v77 = 0;
    v76 = 1;
    v79 = 0x1096366;
    v78 = 0xf0;
    v83 = 1;
    v84 = 0;
    v23 = v53;
    if ((unsigned long)(v14 - v53) < 2) goto label_1025ff01c;
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x40);
    v23 = v22;
label_1025ff01c:
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8IpwkmZUuEM_11thread_view(&v14,v23,2,8,0x40);
  }
  v18 = &v52[v53 * 8];
  v20 = *(unsigned long *)&v26[0x18];
  v21 = *(unsigned long *)&v26[0x20];
  v29 = *(unsigned long *)&v26[0x28];
  *v18 = *(unsigned long *)&v26[0x10];
  v18[1] = v20;
  v18[2] = v21;
  v18[3] = v29;
  v20 = *(unsigned long *)&v26[0x38];
  v21 = *(unsigned long *)&v26[0x40];
  v29 = *(unsigned long *)&v26[0x48];
  v18[4] = *(unsigned long *)&v26[0x30];
  v18[5] = v20;
  v18[6] = v21;
  v18[7] = v29;
  v18[8] = CONCAT71(v73,v72);
  v18[9] = CONCAT71(v75,v74);
  v18[10] = CONCAT71(v77,v76);
  v18[0xb] = CONCAT71(v79,v78);
  memcpy(&v9[1],&v80,7);
  v9[0] = v16;
  *(unsigned long *)&v9[8] = v81;
  *(unsigned short *)&v10[8] = v83;
  *(unsigned long *)v10 = v82;
  v10[10] = v84;
  memcpy(&v10[0xb],&v85,5);
  *(char (*)[16])&v18[0xc] = *(unsigned __int128 *)v9;
  *(char (*)[16])&v18[0xe] = *(unsigned __int128 *)v10;
  v53 += 2;
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(&v12,a1);
  v20 = (*((void **)a8)[7])(a7,&v12,v11);
  memcpy(&v3,&v28,0x10);
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(&v12,a1);
  v21 = (*((void **)a8)[0xc])(a7,&v12,v11);
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(&v12,a1);
  v24 = ((void **)a8)[8];
  __RNvNtCs8IpwkmZUuEM_11thread_view11pane_layout33prose_layout_context_menu_entries(&v12,*(unsigned __int128 *)v3,v20,v21,(*v24)(a7,&v12,v11));
  v17 = CONCAT71(v59,v58);
  if (v17 <= (unsigned long)(v14 - v53)) { // branch-flip
    v23 = v53;
    if (!v17) goto label_1025fefb8;
  }
  else {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8IpwkmZUuEM_11thread_view(&v14,v53,v17,8,0x40);
  }
  v23 = v53;
  memcpy(&v52[v53 * 8],(void *)CONCAT71(v57,v56),v17 << 6);
label_1025fefb8:
  v53 = v23 + v17;
  if (CONCAT71(v55,v12))
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc((void *)CONCAT71(v57,v56),CONCAT71(v55,v12) << 6,8);
  *a0 = v14;
  a0[1] = (long)v52;
  a0[2] = v53;
  return;
}
