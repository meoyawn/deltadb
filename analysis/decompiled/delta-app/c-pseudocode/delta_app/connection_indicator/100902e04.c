// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::connection_indicator::render
// Address: 0x100902e04; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs8hsSsqM5tuH_9delta_app20connection_indicator6render(unsigned long a0,unsigned int *a1,char (*a2)[16],long a3)
{
  char *v1; // x8
  int v2; // w23
  unsigned int v3; // w23
  char v4 [16]; // q0 | ram 0x10778e1e1 | ram 0x10778e1e2 | ram 0x10778e1e3 | ram 0x10778e1e4 | ram 0x10778e1e5 | ram 0x10778e1e6 | ram 0x10778e1e7 | ram 0x10778e1e8 | ram 0x10778e1e9 | ram 0x10778e1ea | ram 0x10778e1eb | ram 0x10778e1ec | ram 0x10778e1ed | ram 0x10778e1ee | ram 0x10778e1ef | ram 0x10778e1f0 | x1:x0
  char v5 [16]; // q0 | stack - 0x747 | stack - 0x748
  char v6 [16]; // d1 | q1 | stack - 0x87 | stack - 0x8b | stack - 0xe30
  unsigned char *v7; // d0 | d1 | stack - 0x750 | stack - 0xed0 | x8 | x9
  unsigned char v8 [8]; // stack - 0xf48 | w8
  unsigned char v9 [8]; // stack - 0xf30 | w8
  unsigned int *v10; // stack - 0xee8 | x21 | x8
  unsigned char *v11 [2]; // d0 | q0 | stack - 0x748 | stack - 0xec8 | stack - 0xed0
  char v12 [1552]; // stack - 0xd60
  char v13 [8]; // stack - 0xeb0
  long *v14 [2]; // stack - 0xf40 | x8
  long *v15 [2]; // stack - 0xf28 | x8
  long *v16 [4]; // stack - 0xf10 | x8
  unsigned char *v17; // d0 | stack - 0x740 | stack - 0xec0 | x10 | x8
  long v18; // stack - 0xed8 | tmp_ldxn | x1 | x8
  char (*v19)[16]; // stack - 0xee0 | x0 | x22
  unsigned int *v20; // x0 | x21
  long v21; // x1
  unsigned int v22; // w22 | w26 | w8
  char (*v23)[16]; // stack - 0xee0 | x0 | x22
  unsigned char v24; // stack - 0xf18 | w8
  unsigned char v25; // stack - 0xef0 | w22
  char (*v26)[16]; // stack - 0xee0 | x22 | x8
  long v27; // stack - 0xed8 | x1 | x8
  unsigned char *v28; // d0 | stack - 0xec0
  void *v29; // q0 | stack - 0xeb8
  char v30; // stack - 0xea8
  char *v31; // stack - 0xea0
  unsigned long v32; // stack - 0xe98
  unsigned int *v33; // stack - 0xe88 | x0 | x21
  unsigned long v34; // stack - 0xe80
  unsigned long *v35; // stack - 0xe78 | x0
  unsigned long v36; // stack - 0xe70
  unsigned long v37; // stack - 0xe68
  unsigned long v38; // stack - 0xe60
  unsigned int v39; // stack - 0xe50
  unsigned long v40; // d0 | ram 0x107397c48 | stack - 0xe4c
  char v41; // stack - 0xe44
  unsigned short v42; // stack - 0xe43
  unsigned long v43; // d0 | stack - 0x9b | stack - 0xe40
  unsigned long v44; // q0 | stack - 0x93 | stack - 0xe38
  unsigned long v45; // d0 | stack - 0xe20
  undefined7 v46; // stack - 0xe18
  unsigned int v47; // stack - 0x6c | stack - 0xe11 | w8
  unsigned long v48; // d0 | stack - 0x130 | stack - 0xe00
  unsigned long v49; // q0 | stack - 0x128 | stack - 0xdf8
  unsigned long v50; // d1 | stack - 0x120 | stack - 0xdf0
  unsigned long v51; // q1 | stack - 0x118 | stack - 0xde8
  unsigned long v52; // d0 | stack - 0x110 | stack - 0xde0
  unsigned long v53; // q0 | stack - 0x108 | stack - 0xdd8
  unsigned long v54; // d1 | stack - 0x100 | stack - 0xdd0
  unsigned long v55; // q1 | stack - 0xdc8 | stack - 0xf8
  unsigned long v56; // d0 | stack - 0xdc0 | stack - 0xf0
  unsigned long v57; // q0 | stack - 0xdb8 | stack - 0xe8
  unsigned long v58; // d1 | stack - 0xdb0 | stack - 0xe0
  unsigned long v59; // q1 | stack - 0xd8 | stack - 0xda8
  unsigned long v60; // d0 | stack - 0xd0 | stack - 0xda0
  unsigned long v61; // q0 | stack - 0xd98
  unsigned long v62; // d1 | stack - 0xc0 | stack - 0xd90
  unsigned long v63; // q1 | stack - 0xd88
  unsigned long v64; // d0 | stack - 0xb0 | stack - 0xd80
  unsigned long v65; // q0 | stack - 0xa8 | stack - 0xd78
  unsigned int v66; // stack - 0xa0 | stack - 0xd70 | w8
  unsigned char v67; // stack - 0x748 | w8
  undefined7 v68; // stack - 0x747
  void *v69; // q0 | stack - 0x738 | stack - 0xeb8
  char v70 [16]; // q0 | q1 | stack - 0x730
  char v71 [16]; // d0 | q0 | q1 | stack - 0x720
  unsigned long v72; // stack - 0x220
  unsigned long v73; // stack - 0x210
  unsigned long v74; // stack - 0x208
  unsigned long v75; // stack - 0x200
  unsigned int v76; // stack - 0x1f8
  unsigned int v77; // stack - 0x1f0
  char v78; // stack - 0x1d0
  char v79; // stack - 0x1c8
  char v80; // stack - 0x1c0
  char *v81; // stack - 0x1b8
  unsigned long v82; // stack - 0x1b0
  char v83; // stack - 0x1a0
  char v84; // stack - 0x188
  char v85; // stack - 0x170
  char v86; // stack - 0x158
  unsigned long v87; // stack - 0x140
  unsigned long v88; // d0 | stack - 0x130
  unsigned long v89; // q0 | stack - 0x128
  unsigned long v90; // d1 | stack - 0x120
  unsigned long v91; // q1 | stack - 0x118
  unsigned long v92; // d0 | stack - 0x110
  unsigned long v93; // q0 | stack - 0x108
  unsigned long v94; // d1 | stack - 0x100
  unsigned long v95; // q1 | stack - 0xf8
  unsigned long v96; // d0 | stack - 0xf0
  unsigned long v97; // q0 | stack - 0xe8
  unsigned long v98; // d1 | stack - 0xe0
  unsigned long v99; // q1 | stack - 0xd8
  unsigned long v100; // d0 | stack - 0xd0
  unsigned int v101; // stack - 0xc8
  unsigned int v102; // stack - 0xc4
  unsigned long v103; // d1 | stack - 0xc0
  unsigned int v104; // stack - 0xb8
  unsigned int v105; // stack - 0xb4
  unsigned long v106; // d0 | stack - 0xb0
  unsigned long v107; // q0 | stack - 0xa8
  unsigned int v108; // stack - 0xa0 | w8
  char v109; // stack - 0x9c
  unsigned long v110; // d0 | stack - 0x9b
  unsigned long v111; // q0 | stack - 0x93
  unsigned int v112; // stack - 0x8b
  char v113 [12]; // stack - 0x87
  undefined7 v114; // stack - 0x7b
  unsigned long v115; // d0 | ram 0x106fee0c0 | stack - 0x74
  unsigned int v116; // stack - 0x6c | w8
  
  *(unsigned __int128 *)v4 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a3 + 0x28,*a1,a1[1]);
  if ((SUB168(*(unsigned __int128 *)v4,0)) && ((**(void **)(SUB168(*(unsigned __int128 *)v4,8) + 0x18))(&v7), CONCAT71(v68,v67) == 0x22a9e62a4aef519b && v7 == (unsigned char *)0x24dcddb6fbfbadb6)) {
    __RNvMs7_NtCsf6Ugp14WWaS_9delta_app13cloud_sessionNtB5_12CloudSession16connection_state(&v7,SUB168(*(unsigned __int128 *)v4,0),a3);
    __RNvNtCs8hsSsqM5tuH_9delta_app20connection_indicator15summary_wording(v8,&v7);
    if (((unsigned char *)0x5 <= v7) && (0x19 <= v67)) {
      v18 = *(long *)v17;
      *(long *)v17 = v18 + -1;
      LORelease();
      if (v18 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&v17);
      }
    }
    v2 = *(int *)*a2;
    if (v2) { // branch-flip
      *(unsigned __int128 *)v4 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a3 + 0x28,v2,((unsigned int *)*a2)[1]);
      if ((!SUB168(*(unsigned __int128 *)v4,0)) || ((**(void **)(SUB168(*(unsigned __int128 *)v4,8) + 0x18))(&v7), CONCAT71(v68,v67) != -0x2344e38188eb87cd || v7 != (unsigned char *)0x478b2f588ca61d1f)) {
        __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic("readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson.gitHEADETagNoneSome",4,"thread_view::ThreadViewdelta_common::network_status::NetworkStatusdelta_app::cloud_session::CloudSession",0x17,s_109536968); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v22 = __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView20connectivity_summary(SUB168(*(unsigned __int128 *)v4,0),a3) & 0xff;
      v23 = (char (*)[16])(unsigned long)v25;
      if (2 <= v22) { // branch-flip
        if (v22 == 2)
          v23 = (char (*)[16])0x3;
      }
      else if (v22) {
        v22 = 2;
        if (v25 == 3)
          v22 = 3;
        v23 = (char (*)[16])(unsigned long)v22;
        v22 = 1;
      }
    }
    else {
      v23 = (char (*)[16])(unsigned long)v25;
      v22 = 0xff;
    }
    v7 = v8;
    v17 = v9;
    v68 = 0x106a007;
    v67 = 0x94;
    v69 = __RNvXs5_CsamPR2zE3gqe_18gpui_shared_stringNtB5_12SharedStringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v10,0x10935fa45,&v7);
    v19 = v23;
    if (!v2) goto label_10090302c;
    if (1 < v22) {
      if (v22 != 2) goto label_10090302c;
      if ((unsigned long)((long)v10 - v27) < 0x28)
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(&v10,v27,0x28,1,1);
      v1 = &(*v26)[v27];
      *(char (*)[16])v1 = *(unsigned __int128 *)&s_10778e161[0x90];
      *(unsigned long *)&v1[0x10] = *(unsigned long *)&s_10778e161[0xa0];
      *(unsigned long *)&v1[0x18] = *(unsigned long *)&s_10778e161[0xa8];
      *(unsigned long *)&v1[0x20] = *(unsigned long *)&s_10778e161[0xb0];
      v27 += 0x28;
      goto label_100903028;
    }
    if (!v22) goto label_10090302c;
    v18 = v27;
    if ((unsigned long)((long)v10 - v27) < 0x2e) goto label_100903454;
    while( true ) {
      v1 = &(*v26)[v27];
      *(unsigned long *)v1 = *(unsigned long *)&s_10778e161[0x62];
      *(unsigned long *)&v1[8] = *(unsigned long *)&s_10778e161[0x6a];
      *(unsigned long *)&v1[0x10] = *(unsigned long *)&s_10778e161[0x72];
      *(unsigned long *)&v1[0x18] = CONCAT26(*(unsigned short *)&s_10778e161[0x80],s_10778e161._122_6_);
      v4[2] = s_10778e161[0x82];
      v4[3] = s_10778e161[0x83];
      v4[4] = s_10778e161[0x84];
      v4[5] = s_10778e161[0x85];
      v4[6] = s_10778e161[0x86];
      v4[7] = s_10778e161[0x87];
      v4[8] = s_10778e161[0x88];
      v4[9] = s_10778e161[0x89];
      v4[10] = s_10778e161[0x8a];
      v4[0xb] = s_10778e161[0x8b];
      v4[0xc] = s_10778e161[0x8c];
      v4[0xd] = s_10778e161[0x8d];
      v4[0xe] = s_10778e161[0x8e];
      v4[0xf] = s_10778e161[0x8f];
      v4[0] = s_10778e161[0x80];
      v4[1] = s_10778e161[0x81];
      *(char (*)[16])&v1[0x1e] = *(unsigned __int128 *)v4;
      v27 += 0x2e;
label_100903028:
      v19 = v23;
label_10090302c:
      __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v11,a1);
      __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(&v7,0x109536c60);
      v79 = 2;
      v80 = 0x18;
      v81 = "connection-indicator-triggera sequencelayoutTooBiglenBadOffsetmsgCustomIORightTimelineId";
      v82 = 0x1c;
      v109 = 5;
      v112 = CONCAT13(0xff,(undefined3)v112);
      v101 = 0;
      v105 = 0;
      v76 = 0xffffffff;
      v77 = 0xffffffff;
      v72 = 0;
      v108 = 0x1010101;
      v83 = 0xff;
      v84 = 0xff;
      v85 = 0xff;
      v86 = 0xff;
      v87 = 0;
      v88 = 0;
      v115 = dat_106fee0c0;
      v90 = 0;
      v92 = 0;
      v73 = 0;
      v74 = 8;
      v75 = 0;
      v94 = 0;
      v95 = 0;
      v96 = 0;
      v97 = 0;
      v98 = 0;
      v99 = 0;
      v100 = 0;
      v78 = 2;
      memcpy(v12,&v7,0x610);
      v23 = v26;
      a1 = v10;
      v61 = CONCAT44(v102,v101);
      v63 = CONCAT44(v105,v104);
      v60 = v100;
      v62 = v103;
      v64 = v106;
      v65 = v107;
      v66 = v108;
      v52 = v92;
      v53 = v93;
      v54 = v94;
      v55 = v95;
      v56 = v96;
      v57 = v97;
      v58 = v98;
      v59 = v99;
      v48 = v88;
      v49 = v89;
      v50 = v90;
      v51 = v91;
      memcpy(&v6[4],&v113,0xc);
      *(unsigned int *)v6 = v112;
      v43 = v110;
      v44 = v111;
      v46 = (undefined7)((unsigned long)v115 >> 8);
      v45 = CONCAT17((char)v115,v114);
      v47 = v116;
      v3 = *(unsigned int *)(((unsigned long)v19 & 0xffffffff) * 4 + 0x10776ba30);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&v7,v26,v27);
      if (a1)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23,a1,1);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v19 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8);
      if (v19) { // branch-flip
        v5[8] = v67;
        *(unsigned long *)v5 = (unsigned long)v7;
        memcpy(&v5[9],&v68,7);
        *v19 = *(unsigned __int128 *)v5;
        *(unsigned char **)v19[1] = v17;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v20 = (unsigned int *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x870,8);
        v23 = v19;
        if (!v20) goto label_10090343c;
        memcpy(v20,v12,0x610);
        *(unsigned long *)((long)v20 + 0x6b5) = v43;
        *(unsigned long *)((long)v20 + 0x6bd) = v44;
        *(unsigned long *)((long)v20 + 0x6c5) = *(unsigned long *)v6;
        *(unsigned long *)((long)v20 + 0x6cd) = *(unsigned long *)&v6[8];
        *(unsigned long *)((long)v20 + 0x6d5) = v45;
        *(unsigned long *)((long)v20 + 0x6dd) = CONCAT17((char)v47,v46);
        *(unsigned long *)&v20[0x1a0] = v60;
        *(unsigned long *)&v20[0x1a2] = v61;
        *(unsigned long *)&v20[0x1a4] = v62;
        *(unsigned long *)&v20[0x1a6] = v63;
        *(unsigned long *)&v20[0x1a8] = v64;
        *(unsigned long *)&v20[0x1aa] = v65;
        *(unsigned long *)&v20[400] = v52;
        *(unsigned long *)&v20[0x192] = v53;
        *(unsigned long *)&v20[0x194] = v54;
        *(unsigned long *)&v20[0x196] = v55;
        *(unsigned long *)&v20[0x198] = v56;
        *(unsigned long *)&v20[0x19a] = v57;
        *(unsigned long *)&v20[0x19c] = v58;
        *(unsigned long *)&v20[0x19e] = v59;
        *(unsigned long *)&v20[0x188] = v48;
        *(unsigned long *)&v20[0x18a] = v49;
        *(unsigned long *)&v20[0x18c] = v50;
        *(unsigned long *)&v20[0x18e] = v51;
        v7 = v11[0];
        v68 = (undefined7)((unsigned long)v11[1] >> 8);
        v67 = (unsigned char)v11[1];
        v17 = v28;
        v69 = v29;
        *(unsigned __int128 *)v70 = *a2;
        *(unsigned __int128 *)v71 = a2[1];
        *(char (**)[16])&v20[0x184] = v19;
        *(unsigned long *)&v20[0x186] = 0x109536548;
        v20[0x1ac] = v66;
        *(char *)&v20[0x1ad] = 5;
        v20[0x1b9] = v47;
        *(unsigned long *)&v20[0x1ba] = 0xfffffffffffffffd;
        v20[0x1f8] = 0;
        a2 = (char (*)[16])0x1;
        v20[0x1fa] = 1;
        v20[0x1fc] = 0;
        v20[0x201] = v3;
        v20[0x206] = 0xffffffff;
        v20[0x20b] = 0xffffffff;
        *(char *)&v20[0x210] = 0xff;
        v20[0x215] = 0xffff003c;
        *(char *)&v20[0x216] = 1;
        *(unsigned long *)&v20[0x218] = 0;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v35 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x50,8);
        a1 = v20;
        if (v35) {
          *v35 = 1;
          v35[1] = 1;
          v35[2] = (unsigned long)v7;
          v35[3] = CONCAT71(v68,v67);
          v35[4] = (unsigned long)v17;
          v35[5] = (unsigned long)v69;
          *(char (*)[16])&v35[6] = *(unsigned __int128 *)v70;
          v35[8] = *(unsigned long *)v71;
          v35[9] = *(unsigned long *)&v71[8];
          v13[0] = 2;
          v30 = 0x18;
          v31 = "connection-indicatorconnection-indicator-triggera sequencelayoutTooBiglenBadOffsetmsgCustomIORightTimelineId";
          v32 = 0x14;
          v33 = v20;
          v34 = 0x10953e0c0;
          v36 = 0x10953df00;
          v41 = 0;
          v37 = 0;
          v38 = 0;
          v42 = 2;
          v39 = 1;
          v40 = dat_107397c48;
          __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newINtNtNtCsEUXNfmgVVH_2ui10components12popover_menu11PopoverMenuNtNtBZ_12context_menu11ContextMenuEECs8hsSsqM5tuH_9delta_app(a0,v13);
          if (0x19 <= v8[0]) {
            v18 = *v14[0];
            *v14[0] = v18 + -1;
            LORelease();
            if (v18 == 1) {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v14);
            }
          }
          if (0x19 <= v9[0]) {
            v18 = *v15[0];
            *v15[0] = v18 + -1;
            LORelease();
            if (v18 == 1) {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v15);
            }
          }
          if ((v24 != 0xff) && (0x19 <= v24)) {
            v18 = *v16[0];
            *v16[0] = v18 + -1;
            LORelease();
            if (v18 == 1) {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v16);
            }
          }
          return;
        }
      }
      else {
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18);
label_10090343c:
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x870);
      }
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x50);
      v18 = v21;
label_100903454:
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(&v10,v18,0x2e,1,1);
    }
  }
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic("readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson.gitHEADETagNoneSome",4,"delta_app::cloud_session::CloudSession",0x26,s_109536968);
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic("readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson.gitHEADETagNoneSome",4,"thread_view::ThreadViewdelta_common::network_status::NetworkStatusdelta_app::cloud_session::CloudSession",0x17,s_109536968);
}
