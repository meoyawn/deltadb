// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::render_send_tooltip
// Address: 0x1025fc134; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCs8IpwkmZUuEM_11thread_view19render_send_tooltip(void *a0,unsigned long a1,int a2,void *a3) // return-dupe
{
  unsigned long v1; // x16 | x23
  unsigned long v2; // tmp
  void *v3; // x22
  unsigned int v4; // stack - 0x1b00
  unsigned int v5; // stack - 0x1afc
  unsigned int v6; // stack - 0x650 | w1
  unsigned int v7; // stack - 0x1b10 | stack - 0x650 | w1
  char v8 [1016]; // stack - 0x2aa0
  char v9 [1016]; // stack - 0x2570
  char v10 [24]; // stack - 0xb0
  char v11 [1328]; // stack - 0x2040
  char v12 [80]; // stack - 0x10b0
  char v13 [40]; // stack - 0x88
  char v14 [1328]; // stack - 0x15e0
  char v15 [1016]; // stack - 0xb80
  bool v16; // stack - 0x2ab0 | tmpzr | w8 | zr
  bool v17; // tmpzr | zr
  long v18; // stack - 0x650 | x0 | x12 | x21 | x22 | x23 | x28
  unsigned long *v19; // stack - 0x648 | x0 | x24
  unsigned long v20; // stack - 0x650 | x0 | x25
  unsigned int v21; // w1 | w22
  long v22; // tmp_ldxn | x14 | x8
  char *v23; // x8
  long v24; // x17 | x9
  unsigned long v25; // x9
  unsigned long v26; // x10
  char *v27; // stack - 0x640 | x11 | x8
  unsigned long v28; // x13
  unsigned long v29; // x15
  unsigned int v30; // w19
  long v31; // x21
  unsigned long v32; // x1 | x26
  unsigned long v33; // d2
  unsigned __int128 v34; // q0 | x1:x0
  long v35; // stack - 0x26a8 | x8
  long v36; // stack - 0x2178 | x8
  unsigned long v37; // stack - 0x2060
  unsigned int v38; // stack - 0x1b0c | stack - 0x64c
  unsigned int v39; // stack - 0x1b08 | stack - 0x648
  unsigned int v40; // stack - 0x1b04 | stack - 0x644
  unsigned int v41; // stack - 0x1b00 | stack - 0x640
  unsigned int v42; // stack - 0x1afc | stack - 0x63c
  unsigned long v43; // stack - 0x1af8 | stack - 0x638
  unsigned long v44; // stack - 0x1060
  long v45; // stack - 0xcb8 | x8
  long v46; // stack - 0x788 | x8
  unsigned int v47; // stack - 0x1b0c | stack - 0x64c
  unsigned int v48; // stack - 0x648
  unsigned int v49; // stack - 0x644
  unsigned int v50; // stack - 0x1b00 | stack - 0x640
  unsigned int v51; // stack - 0x1afc | stack - 0x63c
  unsigned long v52; // stack - 0x628 | stack - 0x638 | stack - 0x648 | x1 | x10 | x9
  unsigned long v53; // stack - 0x630
  unsigned long v54; // stack - 0x628 | stack - 0x638 | stack - 0x648 | x1 | x10 | x9
  unsigned long v55; // stack - 0x620
  unsigned int v56; // stack - 0x618
  unsigned short v57; // stack - 0x610
  unsigned int v58; // stack - 0x604
  unsigned int v59; // stack - 0x110
  unsigned int v60; // stack - 0xd0
  char v61; // stack - 0x98
  
  v44 = 0;
  v37 = 0;
  __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&v6);
  if (v6) { // branch-flip
    v39 = v48;
    v38 = v47;
    v40 = v49;
    v43 = v52;
    v42 = v51;
    v41 = v50;
    v7 = v6;
    v34 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner((long)a3 + 0x28,v6,v47);
    v18 = SUB168(v34,0);
    if ((!v18) || ((**(void **)(SUB168(v34,8) + 0x18))(&v6), CONCAT44(v49,v48) != -0x2344e38188eb87cd || CONCAT44(v47,v6) != 0x478b2f588ca61d1f)) {
      __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(0x107e3277b,4,0x107e327ba,0x17,0x10962ffc0); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    __RNvMs2_NtCsd3o7nXBhynO_6thread10generationNtB7_6Thread16generation_state(&v6,v18 + 0x290);
    v30 = v6 & 0xff;
    if (v30 == 7)
      (**(void **)(CONCAT44(v49,v48) + 0x20))(v53,CONCAT44(v51,v50),v52);
    if (*(long *)(v18 + 0x290)) { // branch-flip
      v20 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs8IpwkmZUuEM_11thread_view(0x107e44fb7,0x2f);
      v47 = (unsigned int)((unsigned long)v20 >> 0x20);
      v6 = v20;
label_1025fc28c:
      __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v6);
      v17 = 0;
    }
    else {
      v22 = *(long *)(v18 + 0x2130);
      v31 = *(long *)(v18 + 0x2138);
      v24 = *(long *)(v31 + 0x10);
      __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(&v6,(long *)(v18 + 0x290));
      v18 = (**(void **)(v31 + 0x28))(v22 + (v24 - 1U & 0xfffffffffffffff0U) + 0x10,&v6,a3);
      v47 = (unsigned int)((unsigned long)v18 >> 0x20);
      v6 = v18;
      if (v18) goto label_1025fc28c;
      v17 = 1;
    }
    v16 = v30 != 0;
    __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v7);
    v18 = CONCAT44(v40,v39);
    if (v18 != -1) {
      v22 = *(long *)(v18 + 8);
      *(long *)(v18 + 8) = v22 + -1;
      LORelease();
      if (v22 == 1) {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18,0x50,8);
      }
    }
  }
  else {
    v17 = 0;
    v16 = 0;
  }
  __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6v_flex(v8,0x1096365c8);
  *(unsigned long *)(v35 + 0x1b8) = 0x3e80000000000001;
  *(unsigned long *)(v35 + 0x1c0) = 0x3e80000000000001;
  __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(v9,0x1096365e0);
  *(unsigned long *)(v36 + 0x1b8) = 0x3f80000000000001;
  *(unsigned long *)(v36 + 0x1c0) = 0x3f80000000000001;
  *(char *)(v36 + 0x27c) = 6;
  __RNvMs_NtNtNtCsEUXNfmgVVH_2ui10components5label10label_likeNtB4_9LabelLike3new(&v6);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v10,"Send MessagemessageresponsescommentfilesLocal changes to this threadLocal edits (marked above), invalid_encrypted_contentauthenticationpermissioncontent_policyendpoint_not_foundrate_limitoverloadedinvalid_requesttimeoutinternal_serverotherrequest_item_too_largetransportmissing_api_keyrefusalunknowncustomSelect Code BlockSelect AllSelect User MessageSelect All ThreadSystem PromptUser MessagesAssistant ProseTool InputsTool OutputsThinking BlocksCompactionCopy Link to This PositionCopy Link to SelectionRevert Conversation to HereThis Agent ResponseThread as ContentThread as JSONhttps://openrouter.ai//keys/",0xc);
  v61 = 0;
  __RNvXs3_NtNtNtCsEUXNfmgVVH_2ui10components5label5labelNtB5_5LabelNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&v7,&v6,0x10963d438);
  __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v9,&v7);
  v34 = __RNvNtCs8IpwkmZUuEM_11thread_view6action22send_message_keystroke(a3);
  v52 = SUB168(v34,8);
  v47 = 0;
  v6 = 0;
  v49 = SUB164(v34,0xc);
  v48 = SUB164(v34,8);
  v51 = SUB164(v34,4);
  v50 = SUB164(v34,0);
  v53 = 0;
  v55 = 0x2000000020;
  v56 = CONCAT31(SUB43(v56,1),1);
  v57 = 1;
  v54 = v52;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtNtCsknDSj2gI8Pz_4gpui8platform9keystroke19KeybindingKeystrokeEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB2E_10filter_map9FilterMapINtNtNtB2I_3str4iter5SplitcENCNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB4s_10ThreadView14keystroke_hint0ENvMs1_B13_B11_14from_keystrokeEE9from_iterB4s_(&v7,&v6);
  v5 = v42;
  v4 = v41;
  v18 = CONCAT44(v38,v7);
  v3 = (void *)CONCAT44(v40,v39);
  v1 = CONCAT44(v42,v41) * 0x38;
  v34 = __RNvNtCshxvaOLs88l5_5alloc2rc32rc_inner_layout_for_value_layout(8,v1);
  v32 = SUB168(v34,8);
  v20 = SUB168(v34,0);
  v34 = __RNvNtCshxvaOLs88l5_5alloc2rc32rc_inner_layout_for_value_layout(8,v1);
  v19 = SUB168(v34,0);
  if (SUB168(v34,8)) {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v19 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(SUB168(v34,8),v19);
  }
  if (v19) {
    *v19 = 1;
    v19[1] = 1;
    memcpy(&v19[2],v3,v1);
    if (v18)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v18 * 0x38,8);
    v49 = (unsigned int)((unsigned long)v19 >> 0x20);
    v48 = SUB84(v19,0);
    v51 = v5;
    v50 = v4;
    v55 = CONCAT71(SUB87(v55,1),0xff);
    v6 = 2;
    v56 = 0xffffffff;
    v58 = 0;
    __RNvXse_NtNtCsEUXNfmgVVH_2ui10components10keybindingNtB5_10KeyBindingNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&v7,&v6,0x10963d438);
    __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v9,&v7);
    __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8IpwkmZUuEM_11thread_view(&v6,v9);
    __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v8,&v6);
    memcpy(a0,v8,0x530);
    if (!v17) {
label_1025fc85c:
      if (a2) {
        memcpy(&v7,a0,0x530);
        __RNvMs_NtNtNtCsEUXNfmgVVH_2ui10components5label10label_likeNtB4_9LabelLike3new(&v6);
        __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v10,"Right-click to choose the send shortcutStop GenerationSend to Subthreadcmd-entercmd-shift-enterctrl-enteryour unsent prompt",0x27);
        v61 = 0;
        v59 = 2;
        v60 = 0xe;
        __RNvXs3_NtNtNtCsEUXNfmgVVH_2ui10components5label5labelNtB5_5LabelNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(v13,&v6,0x10963d438);
        __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(&v7,v13);
        memcpy(a0,&v7,0x530);
      }
      if (!v16)
        return;
      memcpy(v14,a0,0x530);
      __RNvMs_NtNtCsEUXNfmgVVH_2ui10components7dividerNtB4_7Divider10horizontal(&v6);
      __RNvXse_NtNtCsEUXNfmgVVH_2ui10components7dividerNtB5_7DividerNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&v7,&v6,0x10963d438);
      __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v14,&v7);
      __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(v15,0x109634bf0);
      *(unsigned long *)(v46 + 0x1b8) = 0x3f80000000000001;
      *(unsigned long *)(v46 + 0x1c0) = 0x3f80000000000001;
      *(char *)(v46 + 0x27c) = 6;
      __RNvMs_NtNtNtCsEUXNfmgVVH_2ui10components5label10label_likeNtB4_9LabelLike3new(&v6);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v10,"Stop GenerationSend to Subthreadcmd-entercmd-shift-enterctrl-enteryour unsent prompt",0xf);
      v61 = 0;
      __RNvXs3_NtNtNtCsEUXNfmgVVH_2ui10components5label5labelNtB5_5LabelNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&v7,&v6,0x10963d438);
      __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v15,&v7);
      __RNvMs2_NtNtCsEUXNfmgVVH_2ui10components10keybindingNtB5_10KeyBinding10for_action(&v6,1,0x109634c08,a3);
      __RNvXse_NtNtCsEUXNfmgVVH_2ui10components10keybindingNtB5_10KeyBindingNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&v7,&v6,0x10963d438);
      __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v15,&v7);
      __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8IpwkmZUuEM_11thread_view(&v6,v15);
      __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v14,&v6);
      memcpy(a0,v14,0x530);
      return;
    }
    memcpy(v11,v8,0x530);
    __RNvMs_NtNtCsEUXNfmgVVH_2ui10components7dividerNtB4_7Divider10horizontal(&v6);
    __RNvXse_NtNtCsEUXNfmgVVH_2ui10components7dividerNtB5_7DividerNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&v7,&v6,0x10963d438);
    __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v11,&v7);
    __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(v12,0x109634c40);
    *(unsigned long *)(v45 + 0x1b8) = 0x3f80000000000001;
    *(unsigned long *)(v45 + 0x1c0) = 0x3f80000000000001;
    *(char *)(v45 + 0x27c) = 6;
    __RNvMs_NtNtNtCsEUXNfmgVVH_2ui10components5label10label_likeNtB4_9LabelLike3new(&v6);
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v10,"Send to Subthreadcmd-entercmd-shift-enterctrl-enteryour unsent prompt",0x11);
    v61 = 0;
    __RNvXs3_NtNtNtCsEUXNfmgVVH_2ui10components5label5labelNtB5_5LabelNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&v7,&v6,0x10963d438);
    __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v12,&v7);
    __RNvMs0_CsgLJ1ox8scT6_11platform_osNtB5_8Platform7current(a3);
    if (((long *)a3)[0x81]) { // branch-flip
      v18 = 0;
      v28 = ((unsigned long *)a3)[0x7f];
      v22 = ((long *)a3)[0x7e];
      v34 = ZEXT816(0x6363636363636363);
      v23 = "ctrl-enteryour unsent prompt";
      v25 = 9;
      v26 = 10;
      v27 = "cmd-entercmd-shift-enterctrl-enteryour unsent prompt";
      v29 = v28 & 0xc71ac4e68ddd59f2;
      v33 = *(unsigned long *)(v22 + v29);
      v1 = CONCAT17(-((char)((unsigned long)v33 >> 0x38) == SUB161(v34,7)),CONCAT16(-((char)((unsigned long)v33 >> 0x30) == SUB161(v34,6)),CONCAT15(-((char)((unsigned long)v33 >> 0x28) == SUB161(v34,5)),CONCAT14(-((char)((unsigned long)v33 >> 0x20) == SUB161(v34,4)),CONCAT13(-((char)((unsigned long)v33 >> 0x18) == SUB161(v34,3)),CONCAT12(-((char)((unsigned long)v33 >> 0x10) == SUB161(v34,2)),CONCAT11(-((char)((unsigned long)v33 >> 8) == SUB161(v34,1)),-((char)v33 == SUB161(v34,0))))))))) & 0x8080808080808080;
label_1025fc628:
      if (!v1) {
        if (!(NEON_umaxv(CONCAT17(-((char)((unsigned long)v33 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v33 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v33 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v33 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v33 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v33 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v33 >> 8) == '\xff'),-((char)v33 == '\xff')))))))),1) & 1)) {
          v18 += 8;
          v29 = v29 + v18 & v28;
          v33 = *(unsigned long *)(v22 + v29);
          v1 = CONCAT17(-((char)((unsigned long)v33 >> 0x38) == SUB161(v34,7)),CONCAT16(-((char)((unsigned long)v33 >> 0x30) == SUB161(v34,6)),CONCAT15(-((char)((unsigned long)v33 >> 0x28) == SUB161(v34,5)),CONCAT14(-((char)((unsigned long)v33 >> 0x20) == SUB161(v34,4)),CONCAT13(-((char)((unsigned long)v33 >> 0x18) == SUB161(v34,3)),CONCAT12(-((char)((unsigned long)v33 >> 0x10) == SUB161(v34,2)),CONCAT11(-((char)((unsigned long)v33 >> 8) == SUB161(v34,1)),-((char)v33 == SUB161(v34,0))))))))) & 0x8080808080808080;
          goto label_1025fc628;
        }
        goto label_1025fc6f8;
      }
      v2 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
      v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
      v24 = v22 + (v29 + ((unsigned long)LZCOUNT(v2 >> 0x20 | v2 << 0x20) >> 3) & v28) * -0x20;
      if (*(long *)(v24 + -0x18) != -0x38e53b197222a60e || *(long *)(v24 + -0x20) != -0x2d620ed814110a65) {
        v1 = v1 - 1 & v1;
        goto label_1025fc628;
      }
      v18 = *(long *)(v24 + -0x10);
      (**(void **)(*(long *)(v24 + -8) + 0x18))(&v6,v18);
      if (CONCAT44(v49,v48) != -0x38e53b197222a60e || CONCAT44(v47,v6) != -0x2d620ed814110a65) {
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1096571f0);
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v20,v32); // return-dupe
        __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(0x107e3277b,4,0x107e327ba,0x17,0x10962ffc0);
      }
      if (!(*(unsigned char *)(v18 + 0x1cb) & 1)) goto label_1025fc6e0;
      v23 = &dat_106fed6e0;
      v25 = 0xf;
      v26 = 0x10;
      v27 = "cmd-shift-enterctrl-enteryour unsent prompt";
    }
    else {
label_1025fc6e0:
      v23 = "ctrl-enteryour unsent prompt";
      v25 = 9;
      v26 = 10;
      v27 = "cmd-entercmd-shift-enterctrl-enteryour unsent prompt";
    }
label_1025fc6f8:
    v17 = (v21 & 0xff) != 2;
    v52 = v25;
    if (v17)
      v52 = v26;
    v47 = 0;
    v6 = 0;
    v49 = 0;
    v48 = (unsigned int)v52;
    if (v17)
      v27 = v23;
    v51 = (unsigned int)((unsigned long)v27 >> 0x20);
    v50 = SUB84(v27,0);
    v53 = 0;
    v55 = 0x2000000020;
    v56 = CONCAT31(SUB43(v56,1),1);
    v57 = 1;
    v54 = v52;
    __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtNtCsknDSj2gI8Pz_4gpui8platform9keystroke19KeybindingKeystrokeEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB2E_10filter_map9FilterMapINtNtNtB2I_3str4iter5SplitcENCNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB4s_10ThreadView14keystroke_hint0ENvMs1_B13_B11_14from_keystrokeEE9from_iterB4s_(&v7,&v6);
    v5 = v42;
    v4 = v41;
    v18 = CONCAT44(v38,v7);
    v3 = (void *)CONCAT44(v40,v39);
    v1 = CONCAT44(v42,v41) * 0x38;
    v34 = __RNvNtCshxvaOLs88l5_5alloc2rc32rc_inner_layout_for_value_layout(8,v1);
    v32 = SUB168(v34,8);
    v20 = SUB168(v34,0);
    v34 = __RNvNtCshxvaOLs88l5_5alloc2rc32rc_inner_layout_for_value_layout(8,v1);
    v19 = SUB168(v34,0);
    if (SUB168(v34,8)) {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v19 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(SUB168(v34,8),v19);
    }
    if (v19) {
      *v19 = 1;
      v19[1] = 1;
      memcpy(&v19[2],v3,v1);
      if (v18)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v18 * 0x38,8);
      v49 = (unsigned int)((unsigned long)v19 >> 0x20);
      v48 = SUB84(v19,0);
      v51 = v5;
      v50 = v4;
      v55 = CONCAT71(SUB87(v55,1),0xff);
      v6 = 2;
      v56 = 0xffffffff;
      v58 = 0;
      __RNvXse_NtNtCsEUXNfmgVVH_2ui10components10keybindingNtB5_10KeyBindingNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&v7,&v6,0x10963d438);
      __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v12,&v7);
      __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8IpwkmZUuEM_11thread_view(&v6,v12);
      __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v11,&v6);
      memcpy(a0,v11,0x530);
      goto label_1025fc85c;
    }
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v20,v32);
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(0x107e3277b,4,0x107e327ba,0x17,0x10962ffc0);
}
