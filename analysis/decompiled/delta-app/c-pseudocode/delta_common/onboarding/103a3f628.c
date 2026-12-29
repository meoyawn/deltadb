// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::onboarding::LlmProviderOnboarding>::new_with_zed_organizations
// Address: 0x103a3f628; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs7_NtCs5yj3heXl1W2_12delta_common10onboardingNtB5_21LlmProviderOnboarding26new_with_zed_organizations(struct_167 *a0,unsigned long *a1,char (*a2)[16],long *a3,struct_124 *a4,struct_168 *a5)
{
  char v1 [16]; // q0 | stack - 0x1a0 | stack - 0x1a8 | stack - 0x1ac | stack - 0x1b0 | stack - 0x200 | stack - 0x398 | stack - 0x3a0 | x22
  char v2 [16]; // d1 | q0 | q1 | stack - 0x1a8 | stack - 0x1ac | stack - 0x1b0 | stack - 0x380
  char v3 [16]; // q1 | stack - 0x198 | stack - 0x370
  char v4 [16]; // q2 | stack - 0x168 | stack - 0x170
  char v5 [16]; // q3 | stack - 0x158 | stack - 0x160
  char v6 [16]; // q0 | ram 0x10975e9d0 | ram 0x10975f898 | stack - 0x3a0 | stack - 0x460 | x1:x0
  unsigned long *v7; // x0 | x21 | x24
  char *v8; // stack - 0x1a0 | stack - 0x428
  unsigned int v9; // stack - 0x1b0
  long v10; // stack - 0x418 | x19
  unsigned char v11 [8]; // stack - 0x1d0 | w8
  char *v12; // d0 | d1 | stack - 0x1a0 | stack - 0x200 | stack - 0x3a0 | x19 | x22 | x25
  char v13 [16]; // d0 | q0 | ram 0x10975f898 | stack - 0x320 | stack - 0x3a0 | stack - 0x418 | stack - 0x460 | w8 | x0 | x19 | x25
  long *v14; // q0 | stack - 0x120 | stack - 0x88 | x8
  unsigned long v15; // d1 | stack - 0x400
  unsigned long v16; // d0 | stack - 0x3e0
  char v17 [32]; // stack - 0x340
  unsigned long *v18; // q0 | q1 | stack - 0x1f8 | x8
  unsigned long v19; // d0 | stack - 0x90
  char *v20; // d0 | d1 | stack - 0x190 | stack - 0x200
  unsigned long v21; // d1 | stack - 0x170
  char v22 [17]; // stack - 0x71
  bool v23; // cy | tmpcy | w19
  long v24; // stack - 0x440 | tmp_ldxn | x10 | x13 | x19 | x21 | x24 | x8 | x9
  int v25; // w0
  unsigned long *v26; // x0 | x1 | x23
  unsigned long *v27; // stack - 0x468 | x0 | x23
  unsigned long *v28; // x0 | x24
  unsigned long v29; // ram 0x10975f8a8 | stack - 0x310 | x0 | x22 | x27
  unsigned long v30; // x0 | x27
  unsigned long v31; // x0
  unsigned char *v32; // x8
  unsigned char *v33; // x15 | x8
  long *v34; // x8 | x9
  long v35; // ram 0x1099fcbc0 | stack - 0x1a8 | stack - 0x1b0 | stack - 0x320 | stack - 0x418 | tmp_ldxn | tmp_stxn | x12 | x19 | x21 | x8 | x9
  unsigned long v36; // x10
  unsigned long v37; // x1 | x16 | x28
  char *v38; // stack - 0x1a0 | stack - 0x200 | stack - 0x3a0 | x22
  long v39; // ram 0x1099fcbc0 | stack - 0x460 | tmp_ldxn | tmp_stxn | x14 | x21 | x23 | x8
  char **v40; // stack - 0x320 | x25
  long v41; // tmp_ldxn | x0 | x11 | x19 | x26 | x8
  void *v42; // stack - 0x318 | stack - 0x410 | x27
  char **v43; // x28
  unsigned long v44; // q0
  unsigned long v45; // d1
  char v46 [16]; // d1 | q1 | q2 | stack - 0x198 | stack - 0x1a0 | stack - 0x390 | x0
  unsigned long v47; // q1
  unsigned __int128 v48; // x1:x0
  unsigned long v49; // stack - 0x408 | stack - 0x470 | x10 | x9
  unsigned long *v50; // stack - 0x468 | x0 | x11 | x23
  long v51; // stack - 0x460 | x10 | x21
  unsigned long v52; // stack - 0x430 | x10
  void *v53; // stack - 0x410 | x27 | x8
  unsigned long v54; // stack - 0x408 | stack - 0x470 | x9
  unsigned long v55; // q1 | stack - 0x3f8
  unsigned long v56; // d0 | stack - 0x3f0
  unsigned long v57; // q0 | stack - 0x3e8
  unsigned long v58; // q0 | stack - 0x3d8
  unsigned long v59; // d1 | stack - 0x3d0
  unsigned long v60; // q1 | stack - 0x3c8
  char v61 [16]; // d0 | q0 | stack - 0x3c0
  unsigned long v62; // stack - 0x3b0 | x8 | x9
  unsigned long v63; // stack - 0x350
  unsigned long v64; // q0 | stack - 0x198 | stack - 0x348
  char v65 [16]; // d1 | q1 | ram 0x10975f8a8 | stack - 0x310 | stack - 0x390 | x27 | x8
  unsigned char *v66; // stack - 0x1f0 | x0 | x8
  unsigned long v67; // q1 | stack - 0x1c8
  char v68 [16]; // q2 | stack - 0x1c0
  unsigned int v69; // stack - 0x1ac
  long v70; // q0 | q1 | stack - 0x1a8 | stack - 0x398 | x9
  char *v71; // d0 | d1 | stack - 0x1a0 | stack - 0x200 | stack - 0x3a0 | stack - 0x428 | x22
  unsigned long v72; // d0 | q0 | q1 | stack - 0x198
  unsigned long *v73; // q0 | q1 | stack - 0x188 | stack - 0x1f8
  char v74 [16]; // d1 | q1 | q2 | stack - 0x180 | stack - 0x1c0 | stack - 0x370
  unsigned long v75; // q1 | stack - 0x168 | stack - 0x1a8
  unsigned long v76; // stack - 0x160
  unsigned long v77; // q0 | stack - 0x158 | stack - 0x198
  unsigned long v78; // d0 | stack - 0x128 | stack - 0x320 | stack - 0x90 | w8
  unsigned long v79; // stack - 0x118 | stack - 0x310 | stack - 0x80 | x8
  long *v80; // q0 | stack - 0x88
  unsigned long v81; // stack - 0x80 | x8
  
  v49 = 0;
  v38 = a5->field_0x0;
  *(unsigned __int128 *)v6 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(&v38[0x28],*(unsigned int *)a1,((unsigned int *)a1)[1]);
  v41 = SUB168(*(unsigned __int128 *)v6,0);
  if ((!v41) || ((**(void **)(SUB168(*(unsigned __int128 *)v6,8) + 0x18))(&v9), v70 != -0x4bf75b26fbd50ca1 || CONCAT44(v69,v9) != 0x7e7e69e1564a67fc))
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic("readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson.gitHEADETagNoneSome",4,"delta_common::model_registry::LanguageModelRegistrydelta_common::inbox::InboxPopoverdelta_common::inbox::Inboxui::components::context_menu::ContextMenu",0x33,s_10975c6d0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  v35 = *(long *)(v41 + 8);
  v70 = v35 + *(long *)(v41 + 0x10) * 0x40;
  v69 = (unsigned int)((unsigned long)v35 >> 0x20);
  v9 = (unsigned int)v35;
  v71 = v38;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs5yj3heXl1W2_12delta_common10onboarding14ApiKeyProviderEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters10filter_map9FilterMapINtNtB2z_3map3MapINtNtNtCsdUSM20XaA0S_8indexmap3map4iter6ValuesNtCs275vtTs9oZI_19language_model_core23LanguageModelProviderIdNtNtB15_14model_registry18RegisteredProviderENCNvMs6_B5z_NtB5z_21LanguageModelRegistry9providers0ENCNvMs7_B13_NtB13_21LlmProviderOnboarding17api_key_providers0EE9from_iterB15_(&v10,&v9);
  if (v54) { // branch-flip
    if (4 <= v54) { // branch-flip
      v41 = 0;
      v35 = 0;
      v24 = 0;
      v39 = 0;
      v36 = v54 & 0xfffffffffffffffc;
      v33 = &((unsigned char *)v53)[0x148];
      v37 = v54 & 0xfffffffffffffffc;
      do {
        v41 += (unsigned long)v33[-0xe0];
        v35 += (unsigned long)v33[-0x70];
        v24 += (unsigned long)*v33;
        v39 += (unsigned long)v33[0x70];
        v33 = &v33[0x1c0];
        v37 -= 4;
      } while (v37);
      v41 = v39 + v24 + v35 + v41;
      if (v54 == v36) goto label_103a3f784;
    }
    else {
      v36 = 0;
      v41 = 0;
    }
    v35 = v54 - v36;
    v33 = &((unsigned char *)v53)[v36 * 0x70 + 0x68];
    do {
      v32 = &v33[0x70];
      v41 += (unsigned long)*v33;
      v35 -= 1;
      v33 = v32;
    } while (v35);
  }
  else {
    v41 = 0;
  }
label_103a3f784:
  *(long *)&v38[0x568] = *(long *)&v38[0x568] + 1;
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtCs6PNnNduvsdy_10text_input9TextInputECs5yj3heXl1W2_12delta_common(v11,&v38[0x28]);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v12,v11);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&v1[8],v11);
  *(unsigned long *)v1 = (unsigned long)v38;
  __RNvMs2_Cs6PNnNduvsdy_10text_inputNtB5_9TextInput3new(&v9,v1);
  __RNvMs2_Cs6PNnNduvsdy_10text_inputNtB5_9TextInput10set_masked(&v9,1,v1);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v13,0x10829a734,0xb);
  if (0x19 <= (unsigned char)v78) {
    v35 = *v14;
    *v14 = v35 + -1;
    LORelease();
    if (v35 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&v14);
    }
  }
  v78 = *(unsigned long *)v13;
  v14 = (long *)*(unsigned long *)&v13[8];
  v79 = *(unsigned long *)v65;
  memcpy(v13,&v9,0x118);
  if (*(unsigned long *)v46 != -1) {
    v35 = *(long *)(*(unsigned long *)v46 + 8);
    *(long *)(*(unsigned long *)v46 + 8) = v35 + -1;
    LORelease();
    if (v35 == 1) {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v46,0x50,8);
    }
  }
  if (*(long *)&v38[0x148]) // branch-flip
    v72 = *(unsigned long *)(*(long *)&v38[0x140] + *(long *)&v38[0x148] * 8 + -8);
  else {
    v72 = 0;
  }
  v20 = v12;
  v73 = v18;
  v71 = SUB168(dat_106fed610,8);
  v8 = v71;
  v70 = SUB168(dat_106fed610,0);
  v35 = v70;
  v9 = 5;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v38,&v9);
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtCs6PNnNduvsdy_10text_input9TextInputECs5yj3heXl1W2_12delta_common(&v15,&v38[0x28],v11,v13);
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v38);
  *(long *)&v38[0x568] = *(long *)&v38[0x568] + 1;
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtCs6PNnNduvsdy_10text_input9TextInputECs5yj3heXl1W2_12delta_common(v11,&v38[0x28]);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v12,v11);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&v1[8],v11);
  __RNvMs2_Cs6PNnNduvsdy_10text_inputNtB5_9TextInput3new(&v9,v1);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v13,0x10829a71c,0x11);
  if (0x19 <= (unsigned char)v78) {
    v24 = *v14;
    *v14 = v24 + -1;
    LORelease();
    if (v24 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&v14);
    }
  }
  v78 = *(unsigned long *)v13;
  v14 = (long *)*(unsigned long *)&v13[8];
  v79 = *(unsigned long *)v65;
  memcpy(v13,&v9,0x118);
  if (*(unsigned long *)v46 != -1) {
    v24 = *(long *)(*(unsigned long *)v46 + 8);
    *(long *)(*(unsigned long *)v46 + 8) = v24 + -1;
    LORelease();
    if (v24 == 1) {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v46,0x50,8);
    }
  }
  if (*(long *)&v38[0x148]) // branch-flip
    v72 = *(unsigned long *)(*(long *)&v38[0x140] + *(long *)&v38[0x148] * 8 + -8);
  else {
    v72 = 0;
  }
  v20 = v12;
  v73 = v18;
  v9 = 5;
  v70 = v35;
  v71 = v8;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v38,&v9);
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtCs6PNnNduvsdy_10text_input9TextInputECs5yj3heXl1W2_12delta_common(&v16,&v38[0x28],v11,v13);
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v38);
  *(long *)&v38[0x568] = *(long *)&v38[0x568] + 1;
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtCs6PNnNduvsdy_10text_input9TextInputECs5yj3heXl1W2_12delta_common(v17,&v38[0x28]);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v11,v17);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&v18,v17);
  v12 = v38;
  __RNvMs2_Cs6PNnNduvsdy_10text_inputNtB5_9TextInput3new(&v9,&v12);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&v19,0x10829a67b,0xd);
  if (0x19 <= (unsigned char)v78) {
    v24 = *v14;
    *v14 = v24 + -1;
    LORelease();
    if (v24 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&v14);
    }
  }
  v78 = v19;
  v14 = v80;
  v79 = v81;
  memcpy(v13,&v9,0x118);
  if (v66 != (unsigned char *)0xffffffffffffffff) {
    v24 = *(long *)&v66[8];
    *(long *)&v66[8] = v24 + -1;
    LORelease();
    if (v24 == 1) {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,0x50,8);
    }
  }
  if (*(long *)&v38[0x148]) // branch-flip
    v72 = *(unsigned long *)(*(long *)&v38[0x140] + *(long *)&v38[0x148] * 8 + -8);
  else {
    v72 = 0;
  }
  v73 = (unsigned long *)v67;
  memcpy(&v74,&v68,0x10);
  v9 = 5;
  v70 = v35;
  v71 = v8;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v38,&v9);
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtCs6PNnNduvsdy_10text_input9TextInputECs5yj3heXl1W2_12delta_common(&v9,&v38[0x28],v17,v13);
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v38);
  *(unsigned int *)&v1[4] = v69;
  *(unsigned int *)v1 = v9;
  *(unsigned long *)&v1[8] = v70;
  *(unsigned long *)&v46[8] = v72;
  *(unsigned long *)v46 = (unsigned long)v71;
  *(long *)&v38[0x568] = *(long *)&v38[0x568] + 1;
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtCs6PNnNduvsdy_10text_input9TextInputECs5yj3heXl1W2_12delta_common(v17,&v38[0x28]);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v11,v17);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&v18,v17);
  v12 = v38;
  __RNvMs2_Cs6PNnNduvsdy_10text_inputNtB5_9TextInput3new(&v9,&v12);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&v19,0x10829a67b,0xd);
  if (0x19 <= (unsigned char)v78) {
    v24 = *v14;
    *v14 = v24 + -1;
    LORelease();
    if (v24 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&v14);
    }
  }
  v78 = v19;
  v14 = v80;
  v79 = v81;
  memcpy(v13,&v9,0x118);
  if (v66 != (unsigned char *)0xffffffffffffffff) {
    v24 = *(long *)&v66[8];
    *(long *)&v66[8] = v24 + -1;
    LORelease();
    if (v24 == 1) {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,0x50,8);
    }
  }
  if (*(long *)&v38[0x148]) // branch-flip
    v72 = *(unsigned long *)(*(long *)&v38[0x140] + *(long *)&v38[0x148] * 8 + -8);
  else {
    v72 = 0;
  }
  v73 = (unsigned long *)v67;
  memcpy(&v74,&v68,0x10);
  v9 = 5;
  v70 = v35;
  v71 = v8;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v38,&v9);
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtCs6PNnNduvsdy_10text_input9TextInputECs5yj3heXl1W2_12delta_common(&v9,&v38[0x28],v17,v13);
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v38);
  *(unsigned int *)&v2[4] = v69;
  *(unsigned int *)v2 = v9;
  *(unsigned long *)&v2[8] = v70;
  *(unsigned long *)&v3[8] = v72;
  *(unsigned long *)v3 = (unsigned long)v71;
  *(long *)&v38[0x568] = *(long *)&v38[0x568] + 1;
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtCs6PNnNduvsdy_10text_input9TextInputECs5yj3heXl1W2_12delta_common(v17,&v38[0x28]);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v11,v17);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&v18,v17);
  v12 = v38;
  __RNvMs2_Cs6PNnNduvsdy_10text_inputNtB5_9TextInput3new(&v9,&v12);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&v19,0x10829a67b,0xd);
  if (0x19 <= (unsigned char)v78) {
    v24 = *v14;
    *v14 = v24 + -1;
    LORelease();
    if (v24 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&v14);
    }
  }
  v78 = v19;
  v14 = v80;
  v79 = v81;
  memcpy(v13,&v9,0x118);
  if (v66 != (unsigned char *)0xffffffffffffffff) {
    v24 = *(long *)&v66[8];
    *(long *)&v66[8] = v24 + -1;
    LORelease();
    if (v24 == 1) {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,0x50,8);
    }
  }
  if (*(long *)&v38[0x148]) // branch-flip
    v72 = *(unsigned long *)(*(long *)&v38[0x140] + *(long *)&v38[0x148] * 8 + -8);
  else {
    v72 = 0;
  }
  v73 = (unsigned long *)v67;
  memcpy(&v74,&v68,0x10);
  v9 = 5;
  v70 = v35;
  v71 = v8;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v38,&v9);
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtCs6PNnNduvsdy_10text_input9TextInputECs5yj3heXl1W2_12delta_common(&v9,&v38[0x28],v17,v13);
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v38);
  v20 = (char *)*(unsigned long *)v2;
  v73 = (unsigned long *)*(unsigned long *)&v2[8];
  memcpy(&v74,&v3,0x10);
  v21 = CONCAT44(v69,v9);
  v63 = (unsigned long)v71;
  v64 = v72;
  v75 = v70;
  v76 = (unsigned long)v71;
  v77 = v72;
  v69 = SUB164(*(unsigned __int128 *)v1,4);
  v9 = SUB164(*(unsigned __int128 *)v1,0);
  v70 = *(unsigned long *)&v1[8];
  v72 = SUB168(*(unsigned __int128 *)v46,8);
  v71 = SUB168(*(unsigned __int128 *)v46,0);
  v6[0] = a5->field_0x8[0];
  v6[1] = a5->field_0x8[1];
  v6[2] = a5->field_0x8[2];
  v6[3] = a5->field_0x8[3];
  v6[4] = a5->field_0x8[4];
  v6[5] = a5->field_0x8[5];
  v6[6] = a5->field_0x8[6];
  v6[7] = a5->field_0x8[7];
  *(unsigned long *)&v6[8] = a5->field_0x10;
  if (a5->field_0x10 != -1) {
    v34 = (long *)(a5->field_0x10 + 8);
    v24 = *v34;
    *v34 = v24 + 1;
    v35 = dat_1099fcbc0;
    if (v24 < 0) {
      dat_1099fcbc0 = v35;
      (*(void *)SoftwareBreakpoint(1,0x103a40440))(); // jump-as-call, return-dupe
      return;
    }
  }
  *(unsigned long *)v46 = (unsigned long)a5[1].field_0x0;
  v46[8] = a5[1].field_0x8[0];
  v46[9] = a5[1].field_0x8[1];
  v46[10] = a5[1].field_0x8[2];
  v46[0xb] = a5[1].field_0x8[3];
  v46[0xc] = a5[1].field_0x8[4];
  v46[0xd] = a5[1].field_0x8[5];
  v46[0xe] = a5[1].field_0x8[6];
  v46[0xf] = a5[1].field_0x8[7];
  v11[0] = 0;
  *(unsigned long *)&v13[8] = (unsigned long)&v16;
  *(unsigned long *)v13 = (unsigned long)&v12;
  *(unsigned long *)v65 = (unsigned long)v11;
  memcpy(&v1,&v6,0x10);
  v12 = v1;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v38,&v16,"text_input::TextInputdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::inbox::InboxPopoverdelta_common::inbox::Inboxui::components::context_menu::ContextMenu",0x15,v13,0x10975ece0);
  if (v11[0] & 1) {
    v11[0] = 0;
    *(unsigned long *)&v13[8] = (unsigned long)&v9;
    v12 = v1;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v38,&v9,"text_input::TextInputdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::inbox::InboxPopoverdelta_common::inbox::Inboxui::components::context_menu::ContextMenu",0x15,v13,0x10975ed08);
    if (v11[0] & 1) {
      v11[0] = 0;
      v40 = &v12;
      *(unsigned long *)&v13[8] = (unsigned long)&v20;
      *(unsigned long *)v13 = (unsigned long)v40;
      *(unsigned long *)v65 = (unsigned long)v11;
      v12 = v1;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v38,&v20,"text_input::TextInputdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::inbox::InboxPopoverdelta_common::inbox::Inboxui::components::context_menu::ContextMenu",0x15,v13,0x10975ed08);
      if (v11[0] == 1) {
        v11[0] = 0;
        *(unsigned long *)&v13[8] = (unsigned long)&v21;
        v12 = v1;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v38,&v21,"text_input::TextInputdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::inbox::InboxPopoverdelta_common::inbox::Inboxui::components::context_menu::ContextMenu",0x15,v13,0x10975ed08);
        if (v11[0] == 1) {
          memcpy(&v13,&v1,0x10);
          memcpy(&v65,&v46,0x10);
          v11[0] = 0;
          v18 = &v15;
          v66 = v11;
          v12 = v13;
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v38,&v15,"text_input::TextInputdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::inbox::InboxPopoverdelta_common::inbox::Inboxui::components::context_menu::ContextMenu",0x15,&v12,0x10975ed30);
          if (v11[0] & 1) {
            if ((*(unsigned int *)v13) && (*(unsigned long *)&v13[8] != -1)) {
              v35 = *(long *)(*(unsigned long *)&v13[8] + 8);
              *(long *)(*(unsigned long *)&v13[8] + 8) = v35 + -1;
              LORelease();
              if (v35 == 1) {
                DataMemoryBarrier(2,1);
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v13[8],0x50,8);
              }
            }
            v48 = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCs5yj3heXl1W2_12delta_common10onboarding21LlmProviderOnboardingE7observeNtNtBX_14model_registry21LanguageModelRegistryNCNvMs7_BV_BT_26new_with_zed_organizationss5_0EBX_(a5,a1);
            v29 = dat_10975f8a8;
            memcpy(&v6,&dat_10975f898,0x10);
            if ((*a2)[0] != '\xff') { // branch-flip
              v51 = SUB168(dat_10975f898,0);
              memcpy(&v13,&dat_10975f898,0x10);
              *(unsigned long *)v65 = dat_10975f8a8;
              v25 = __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(a2,v13);
              v52 = 0;
              v23 = 0;
              v35 = a3[1];
              if ((v25) && (a4->field_0x0 != 0xff)) {
                v43 = (char **)a3[2];
                if (v43) { // branch-flip
                  v40 = NULL;
                  v39 = (long)v43 * 0x50;
                  v52 = 1;
                  v24 = v35;
                  do {
                    if (__RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v24,a4) & 1) goto label_103a40074;
                    v24 += 0x50;
                    v40 = (char **)((long)v40 + 1);
                    v39 -= 0x50;
                  } while (v39);
                  v52 = 0;
label_103a40074:
                  v23 = v40 < v43;
                }
                else {
                  v23 = 0;
                  v52 = 0;
                }
              }
              v12 = *(char **)*a2;
              v18 = ((unsigned long **)*a2)[1];
              v66 = *(unsigned char **)a2[1];
              memcpy(&v13,&v6,0x10);
              *(unsigned long *)v65 = v29;
              if (((!__RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&v12,v13)) || (!(int)v52)) || (!v23)) {
                *(unsigned __int128 *)v61 = *a2;
                v62 = *(unsigned long *)a2[1];
                v24 = 2;
              }
              else {
                *(unsigned __int128 *)v61 = *a2;
                v62 = *(unsigned long *)a2[1];
                v24 = 2;
                if (!*(char *)(v35 + (long)v40 * 0x50 + 0x49))
                  v24 = 3;
              }
            }
            else {
              v52 = 0;
              v24 = 0;
            }
            v39 = dat_1099fcbc0 + 1;
            v35 = v39;
            if (dat_1099fcbc0 < 0) {
              dat_1099fcbc0 = v35;
              (*(void *)SoftwareBreakpoint(1,0x103a40440))();
              return;
            }
            dat_1099fcbc0 += 2;
            v35 = dat_1099fcbc0;
            if (v39 < 0) {
              dat_1099fcbc0 = v35;
              (*(void *)SoftwareBreakpoint(1,0x103a40440))();
              return;
            }
            v35 = *a3;
            v28 = (unsigned long *)a3[1];
            v39 = a3[2];
            v42 = (void *)(v39 * 0x50);
            *(unsigned __int128 *)v6 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(8,v42);
            v37 = SUB168(*(unsigned __int128 *)v6,8);
            v26 = SUB168(*(unsigned __int128 *)v6,0);
            if (v37) { // branch-flip
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v27 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v37,v26);
              if (v27) goto label_103a40190;
label_103a40410:
              __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v26,v37);
              v7 = v28;
            }
            else {
              v27 = v26;
              if (!v26) goto label_103a40410;
label_103a40190:
              *v27 = 1;
              v27[1] = 1;
              memcpy(&v27[2],v28,(unsigned long)v42);
              if (v35)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v28,v35 * 0x50,8);
              v37 = v54 * 0x70;
              *(unsigned __int128 *)v6 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(8,v37);
              v26 = SUB168(*(unsigned __int128 *)v6,8);
              v28 = SUB168(*(unsigned __int128 *)v6,0);
              v35 = v10;
              v7 = v28;
              v42 = v53;
              v49 = v54;
              v50 = v27;
              v51 = v39;
              if (v26) {
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v7 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v26,v28);
              }
            }
            if (v7) {
              *v7 = 1;
              v7[1] = 1;
              memcpy(&v7[2],v42,v37);
              *(unsigned long *)&v13[8] = (unsigned long)v42;
              *(unsigned long *)v13 = v35;
              *(unsigned long *)&v65[8] = 0;
              *(unsigned long *)v65 = (unsigned long)v22;
              __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs5yj3heXl1W2_12delta_common10onboarding14ApiKeyProviderRNtNtB7_5alloc6GlobalENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBJ_(v13);
              if (v35)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v42,v35 * 0x70,8);
              __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App12focus_handle(a0->field_0x40,v38,0x10975ff68);
              __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App12focus_handle(v13,v38,0x10975ff80);
              v29 = __RNvMsj_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB5_12ScrollHandle3new();
              v30 = __RNvMsj_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB5_12ScrollHandle3new();
              v31 = __RNvMsj_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB5_12ScrollHandle3new();
              v44 = a1[1];
              v45 = a1[2];
              v47 = a1[3];
              a0->field_0x118 = *a1;
              a0->field_0x120 = v44;
              a0->field_0x128 = v45;
              a0->field_0x130 = v47;
              a0->field_0x20 = v24;
              a0->field_0x28 = *(unsigned long *)v61;
              a0->field_0x30 = *(unsigned long *)&v61[8];
              a0->field_0x38 = v62;
              a0->field_0x292 = 0x101;
              a0->field_0x138 = v16;
              a0->field_0x140 = v58;
              a0->field_0x148 = v59;
              a0->field_0x150 = v60;
              a0->field_0x158 = CONCAT44(v69,v9);
              a0->field_0x160 = v70;
              a0->field_0x168 = (unsigned long)v71;
              a0->field_0x170 = v72;
              *(unsigned long *)&v4[8] = v75;
              *(unsigned long *)v4 = v21;
              *(unsigned long *)&v5[8] = v77;
              *(unsigned long *)v5 = v76;
              *(char (*)[16])a0->field_0x198 = *(unsigned __int128 *)v4;
              *(char (*)[16])&a0->field_0x198[0x10] = *(unsigned __int128 *)v5;
              a0->field_0x178 = v20;
              a0->field_0x180 = (unsigned long)v73;
              a0->field_0x188 = *(unsigned long *)v74;
              a0->field_0x190 = *(unsigned long *)&v74[8];
              a0->field_0x90 = 0xff;
              a0->field_0x294 = 0;
              a0->field_0x295 = v24 == 2;
              a0->field_0x296 = v24 == 3;
              a0->field_0x1b8 = STATIC_INNER_SLICE;
              a0->field_0x1c0 = 0;
              a0->field_0x1c8 = STATIC_INNER_SLICE;
              a0->field_0x1d0 = 0;
              a0->field_0xf0 = 0x1a;
              a0->field_0x29b = 0;
              a0->field_0x290 = 0;
              a0->field_0x1d8 = v50;
              a0->field_0x1e0 = v51;
              a0->field_0x0 = v52;
              a0->field_0x8 = v40;
              a0->field_0x1e8 = v7;
              a0->field_0x1f0 = v49;
              a0->field_0x250 = v41;
              a0->field_0x10 = 0;
              a0->field_0x1f8 = v15;
              a0->field_0x200 = v55;
              a0->field_0x208 = v56;
              a0->field_0x210 = v57;
              a0->field_0x60 = *(unsigned long *)v13;
              a0->field_0x68 = *(unsigned long *)&v13[8];
              a0->field_0x70 = *(unsigned long *)v65;
              a0->field_0x78 = *(unsigned long *)&v65[8];
              a0->field_0x218 = v29;
              a0->field_0x220 = v30;
              a0->field_0x228 = v31;
              a0->field_0xc0 = 0xff;
              memcpy(&v6,&dat_10975e9d0,0x10);
              *(char (*)[16])a0->field_0x230 = dat_10975e9c0;
              *(char (*)[16])&a0->field_0x230[0x10] = *(unsigned __int128 *)v6;
              *(unsigned int *)a0->field_0x297 = 0;
              a0->field_0x258 = 0;
              a0->field_0x260 = 0;
              a0->field_0x80 = 0xff;
              a0->field_0x280 = SUB168(v48,0);
              a0->field_0x288 = SUB168(v48,8);
              if ((a4->field_0x0 != 0xff) && (0x19 <= a4->field_0x0)) {
                v34 = a4->field_0x8;
                v41 = *v34;
                *v34 = v41 + -1;
                LORelease();
                if (v41 == 1) {
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&a4->field_0x8);
                }
              }
              return;
            }
            __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v28,v26);
          }
        }
      }
    }
  }
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10975ea98);
  v35 = dat_1099fcbc0;
  dat_1099fcbc0 = v35;
  (*(void *)SoftwareBreakpoint(1,0x103a40440))();
  return;
}
