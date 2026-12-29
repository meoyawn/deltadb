// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::connection_indicator::render
// Address: 0x100902e04; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8hsSsqM5tuH_9delta_app20connection_indicator6render(mut a0: u64, mut a1: *mut u32, mut a2: *mut [u8; 16], mut a3: i64)
{
  let mut v1: *mut u8; // x8
  let mut v2: i32; // w23
  let mut v3: u32; // w23
  let mut v4: [u8; 16]; // q0 | ram 0x10778e1e1 | ram 0x10778e1e2 | ram 0x10778e1e3 | ram 0x10778e1e4 | ram 0x10778e1e5 | ram 0x10778e1e6 | ram 0x10778e1e7 | ram 0x10778e1e8 | ram 0x10778e1e9 | ram 0x10778e1ea | ram 0x10778e1eb | ram 0x10778e1ec | ram 0x10778e1ed | ram 0x10778e1ee | ram 0x10778e1ef | ram 0x10778e1f0 | x1:x0
  let mut v5: [u8; 16]; // q0 | stack - 0x747 | stack - 0x748
  let mut v6: [u8; 16]; // d1 | q1 | stack - 0x87 | stack - 0x8b | stack - 0xe30
  let mut v7: *mut u8; // d0 | d1 | stack - 0x750 | stack - 0xed0 | x8 | x9
  let mut v8: [u8; 8]; // stack - 0xf48 | w8
  let mut v9: [u8; 8]; // stack - 0xf30 | w8
  let mut v10: *mut u32; // stack - 0xee8 | x21 | x8
  let mut v11: [*mut u8; 2]; // d0 | q0 | stack - 0x748 | stack - 0xec8 | stack - 0xed0
  let mut v12: [u8; 1552]; // stack - 0xd60
  let mut v13: [u8; 8]; // stack - 0xeb0
  let mut v14: [*mut i64; 2]; // stack - 0xf40 | x8
  let mut v15: [*mut i64; 2]; // stack - 0xf28 | x8
  let mut v16: [*mut i64; 4]; // stack - 0xf10 | x8
  let mut v17: *mut u8; // d0 | stack - 0x740 | stack - 0xec0 | x10 | x8
  let mut v18: i64; // stack - 0xed8 | tmp_ldxn | x1 | x8
  let mut v19: *mut [u8; 16]; // stack - 0xee0 | x0 | x22
  let mut v20: *mut u32; // x0 | x21
  let mut v21: i64; // x1
  let mut v22: u32; // w22 | w26 | w8
  let mut v23: *mut [u8; 16]; // stack - 0xee0 | x0 | x22
  let mut v24: u8; // stack - 0xf18 | w8
  let mut v25: u8; // stack - 0xef0 | w22
  let mut v26: *mut [u8; 16]; // stack - 0xee0 | x22 | x8
  let mut v27: i64; // stack - 0xed8 | x1 | x8
  let mut v28: *mut u8; // d0 | stack - 0xec0
  let mut v29: *mut *const (); // q0 | stack - 0xeb8
  let mut v30: u8; // stack - 0xea8
  let mut v31: *mut u8; // stack - 0xea0
  let mut v32: u64; // stack - 0xe98
  let mut v33: *mut u32; // stack - 0xe88 | x0 | x21
  let mut v34: u64; // stack - 0xe80
  let mut v35: *mut u64; // stack - 0xe78 | x0
  let mut v36: u64; // stack - 0xe70
  let mut v37: u64; // stack - 0xe68
  let mut v38: u64; // stack - 0xe60
  let mut v39: u32; // stack - 0xe50
  let mut v40: u64; // d0 | ram 0x107397c48 | stack - 0xe4c
  let mut v41: u8; // stack - 0xe44
  let mut v42: u16; // stack - 0xe43
  let mut v43: u64; // d0 | stack - 0x9b | stack - 0xe40
  let mut v44: u64; // q0 | stack - 0x93 | stack - 0xe38
  let mut v45: u64; // d0 | stack - 0xe20
  let mut v46: [u8; 7]; // stack - 0xe18
  let mut v47: u32; // stack - 0x6c | stack - 0xe11 | w8
  let mut v48: u64; // d0 | stack - 0x130 | stack - 0xe00
  let mut v49: u64; // q0 | stack - 0x128 | stack - 0xdf8
  let mut v50: u64; // d1 | stack - 0x120 | stack - 0xdf0
  let mut v51: u64; // q1 | stack - 0x118 | stack - 0xde8
  let mut v52: u64; // d0 | stack - 0x110 | stack - 0xde0
  let mut v53: u64; // q0 | stack - 0x108 | stack - 0xdd8
  let mut v54: u64; // d1 | stack - 0x100 | stack - 0xdd0
  let mut v55: u64; // q1 | stack - 0xdc8 | stack - 0xf8
  let mut v56: u64; // d0 | stack - 0xdc0 | stack - 0xf0
  let mut v57: u64; // q0 | stack - 0xdb8 | stack - 0xe8
  let mut v58: u64; // d1 | stack - 0xdb0 | stack - 0xe0
  let mut v59: u64; // q1 | stack - 0xd8 | stack - 0xda8
  let mut v60: u64; // d0 | stack - 0xd0 | stack - 0xda0
  let mut v61: u64; // q0 | stack - 0xd98
  let mut v62: u64; // d1 | stack - 0xc0 | stack - 0xd90
  let mut v63: u64; // q1 | stack - 0xd88
  let mut v64: u64; // d0 | stack - 0xb0 | stack - 0xd80
  let mut v65: u64; // q0 | stack - 0xa8 | stack - 0xd78
  let mut v66: u32; // stack - 0xa0 | stack - 0xd70 | w8
  let mut v67: u8; // stack - 0x748 | w8
  let mut v68: [u8; 7]; // stack - 0x747
  let mut v69: *mut *const (); // q0 | stack - 0x738 | stack - 0xeb8
  let mut v70: [u8; 16]; // q0 | q1 | stack - 0x730
  let mut v71: [u8; 16]; // d0 | q0 | q1 | stack - 0x720
  let mut v72: u64; // stack - 0x220
  let mut v73: u64; // stack - 0x210
  let mut v74: u64; // stack - 0x208
  let mut v75: u64; // stack - 0x200
  let mut v76: u32; // stack - 0x1f8
  let mut v77: u32; // stack - 0x1f0
  let mut v78: u8; // stack - 0x1d0
  let mut v79: u8; // stack - 0x1c8
  let mut v80: u8; // stack - 0x1c0
  let mut v81: *mut u8; // stack - 0x1b8
  let mut v82: u64; // stack - 0x1b0
  let mut v83: u8; // stack - 0x1a0
  let mut v84: u8; // stack - 0x188
  let mut v85: u8; // stack - 0x170
  let mut v86: u8; // stack - 0x158
  let mut v87: u64; // stack - 0x140
  let mut v88: u64; // d0 | stack - 0x130
  let mut v89: u64; // q0 | stack - 0x128
  let mut v90: u64; // d1 | stack - 0x120
  let mut v91: u64; // q1 | stack - 0x118
  let mut v92: u64; // d0 | stack - 0x110
  let mut v93: u64; // q0 | stack - 0x108
  let mut v94: u64; // d1 | stack - 0x100
  let mut v95: u64; // q1 | stack - 0xf8
  let mut v96: u64; // d0 | stack - 0xf0
  let mut v97: u64; // q0 | stack - 0xe8
  let mut v98: u64; // d1 | stack - 0xe0
  let mut v99: u64; // q1 | stack - 0xd8
  let mut v100: u64; // d0 | stack - 0xd0
  let mut v101: u32; // stack - 0xc8
  let mut v102: u32; // stack - 0xc4
  let mut v103: u64; // d1 | stack - 0xc0
  let mut v104: u32; // stack - 0xb8
  let mut v105: u32; // stack - 0xb4
  let mut v106: u64; // d0 | stack - 0xb0
  let mut v107: u64; // q0 | stack - 0xa8
  let mut v108: u32; // stack - 0xa0 | w8
  let mut v109: u8; // stack - 0x9c
  let mut v110: u64; // d0 | stack - 0x9b
  let mut v111: u64; // q0 | stack - 0x93
  let mut v112: u32; // stack - 0x8b
  let mut v113: [u8; 12]; // stack - 0x87
  let mut v114: [u8; 7]; // stack - 0x7b
  let mut v115: u64; // d0 | ram 0x106fee0c0 | stack - 0x74
  let mut v116: u32; // stack - 0x6c | w8
  
  v4._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a3 + 0x28,*a1,a1[1]);
  if (SUB168(v4._0_16_,0) != 0 && ((**((SUB168(v4._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v7), CONCAT71(v68,v67) == 0x22a9e62a4aef519b && v7 == 0x24dcddb6fbfbadb6 as *mut u8)) {
    __RNvMs7_NtCsf6Ugp14WWaS_9delta_app13cloud_sessionNtB5_12CloudSession16connection_state(&mut v7,SUB168(v4._0_16_,0),a3);
    __RNvNtCs8hsSsqM5tuH_9delta_app20connection_indicator15summary_wording(v8,&mut v7);
    if ((0x5 as *mut u8) <= v7 && (0x19 <= v67)) {
      v18 = *(v17 as *mut i64);
      *(v17 as *mut i64) = v18 + -1;
      LORelease();
      if v18 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v17);
      }
    }
    v2 = *(*a2 as *mut i32);
    if v2 != 0 { // branch-flip
      v4._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a3 + 0x28,v2,*((*a2 as i64 + 4) as *mut u32));
      if (SUB168(v4._0_16_,0) == 0 || ((**((SUB168(v4._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v7), CONCAT71(v68,v67) != -0x2344e38188eb87cd || v7 != 0x478b2f588ca61d1f as *mut u8)) {
        __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,4,_thread_view::ThreadViewdelta_common::network_status::NetworkStatusdelta_app::cloud_session::CloudSession_,0x17,s_109536968); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v22 = __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView20connectivity_summary(SUB168(v4._0_16_,0),a3) & 0xff;
      v23 = (v25 as u64) as *mut [u8; 16];
      if 2 <= v22 { // branch-flip
        if v22 == 2 {
          v23 = 0x3 as *mut [u8; 16];
        }
      }
      else if v22 != 0 {
        v22 = 2;
        if v25 == 3 {
          v22 = 3;
        }
        v23 = (v22 as u64) as *mut [u8; 16];
        v22 = 1;
      }
    }
    else {
      v23 = (v25 as u64) as *mut [u8; 16];
      v22 = 0xff;
    }
    v7 = v8;
    v17 = v9;
    v68 = 0x106a007;
    v67 = 0x94;
    v69 = __RNvXs5_CsamPR2zE3gqe_18gpui_shared_stringNtB5_12SharedStringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v10,0x10935fa45,&mut v7);
    v19 = v23;
    if v2 == 0 {
      /* kuna: unstructured goto to label_10090302c */ panic!("kuna: unstructured goto to label_10090302c");
    }
    if 1 < v22 {
      if v22 != 2 {
        /* kuna: unstructured goto to label_10090302c */ panic!("kuna: unstructured goto to label_10090302c");
      }
      if ((v10 as i64 - v27) as u64) < 0x28 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(&mut v10,v27,0x28,1,1);
      }
      v1 = &mut (*v26)[v27];
      *(v1 as *mut [u8; 16]) = s_10778e161._144_16_;
      *(&mut v1[0x10] as *mut u64) = s_10778e161._160_8_;
      *(&mut v1[0x18] as *mut u64) = s_10778e161._168_8_;
      *(&mut v1[0x20] as *mut u64) = s_10778e161._176_8_;
      v27 += 0x28;
      /* kuna: unstructured goto to label_100903028 */ panic!("kuna: unstructured goto to label_100903028");
    }
    if v22 == 0 {
      /* kuna: unstructured goto to label_10090302c */ panic!("kuna: unstructured goto to label_10090302c");
    }
    v18 = v27;
    if ((v10 as i64 - v27) as u64) < 0x2e {
      /* kuna: unstructured goto to label_100903454 */ panic!("kuna: unstructured goto to label_100903454");
    }
    loop {
      v1 = &mut (*v26)[v27];
      *(v1 as *mut u64) = s_10778e161._98_8_;
      *(&mut v1[8] as *mut u64) = s_10778e161._106_8_;
      *(&mut v1[0x10] as *mut u64) = s_10778e161._114_8_;
      *(&mut v1[0x18] as *mut u64) = CONCAT26(s_10778e161._128_2_,s_10778e161._122_6_);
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
      *(&mut v1[0x1e] as *mut [u8; 16]) = v4._0_16_;
      v27 += 0x2e;
// label_100903028:
      v19 = v23;
// label_10090302c:
      __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v11,a1);
      __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(&mut v7,0x109536c60);
      v79 = 2;
      v80 = 0x18;
      v81 = _connection_indicator_triggera_sequencelayoutTooBiglenBadOffsetmsgCustomIORightTimelineId_;
      v82 = 0x1c;
      v109 = 5;
      v112 = CONCAT13(0xff,v112 as [u8; 3]);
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
      memcpy(v12,&mut v7,0x610);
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
      v6._4_12_ = v113._0_12_;
      v6._0_4_ = v112;
      v43 = v110;
      v44 = v111;
      v46 = ((v115 as u64) >> 8) as [u8; 7];
      v45 = CONCAT17(v115 as u8,v114);
      v47 = v116;
      v3 = *(((v19 as u64 & 0xffffffff) * 4 + 0x10776ba30) as *mut u32);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v7,v26,v27);
      if a1 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23,a1,1);
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v19 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut [u8; 16];
      if v19 != core::ptr::null_mut__ { // branch-flip
        v5[8] = v67;
        v5._0_8_ = v7 as u64;
        v5._9_7_ = v68;
        *v19 = v5._0_16_;
        *(v19[1] as *mut *mut u8) = v17;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v20 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x870,8) as *mut u32;
        v23 = v19;
        if v20 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_10090343c */ panic!("kuna: unstructured goto to label_10090343c");
        }
        memcpy(v20,v12,0x610);
        *((v20 as i64 + 0x6b5) as *mut u64) = v43;
        *((v20 as i64 + 0x6bd) as *mut u64) = v44;
        *((v20 as i64 + 0x6c5) as *mut u64) = v6._0_8_;
        *((v20 as i64 + 0x6cd) as *mut u64) = v6._8_8_;
        *((v20 as i64 + 0x6d5) as *mut u64) = v45;
        *((v20 as i64 + 0x6dd) as *mut u64) = CONCAT17(v47 as u8,v46);
        *(&mut v20[0x1a0] as *mut u64) = v60;
        *(&mut v20[0x1a2] as *mut u64) = v61;
        *(&mut v20[0x1a4] as *mut u64) = v62;
        *(&mut v20[0x1a6] as *mut u64) = v63;
        *(&mut v20[0x1a8] as *mut u64) = v64;
        *(&mut v20[0x1aa] as *mut u64) = v65;
        *(&mut v20[400] as *mut u64) = v52;
        *(&mut v20[0x192] as *mut u64) = v53;
        *(&mut v20[0x194] as *mut u64) = v54;
        *(&mut v20[0x196] as *mut u64) = v55;
        *(&mut v20[0x198] as *mut u64) = v56;
        *(&mut v20[0x19a] as *mut u64) = v57;
        *(&mut v20[0x19c] as *mut u64) = v58;
        *(&mut v20[0x19e] as *mut u64) = v59;
        *(&mut v20[0x188] as *mut u64) = v48;
        *(&mut v20[0x18a] as *mut u64) = v49;
        *(&mut v20[0x18c] as *mut u64) = v50;
        *(&mut v20[0x18e] as *mut u64) = v51;
        v7 = v11[0];
        v68 = ((v11[1] as u64) >> 8) as [u8; 7];
        v67 = v11[1] as u8;
        v17 = v28;
        v69 = v29;
        v70._0_16_ = *a2;
        v71._0_16_ = a2[1];
        *(&mut v20[0x184] as *mut *mut [u8; 16]) = v19;
        *(&mut v20[0x186] as *mut u64) = 0x109536548;
        v20[0x1ac] = v66;
        *(&mut v20[0x1ad] as *mut u8) = 5;
        v20[0x1b9] = v47;
        *(&mut v20[0x1ba] as *mut u64) = 0xfffffffffffffffd;
        v20[0x1f8] = 0;
        a2 = 0x1 as *mut [u8; 16];
        v20[0x1fa] = 1;
        v20[0x1fc] = 0;
        v20[0x201] = v3;
        v20[0x206] = 0xffffffff;
        v20[0x20b] = 0xffffffff;
        *(&mut v20[0x210] as *mut u8) = 0xff;
        v20[0x215] = 0xffff003c;
        *(&mut v20[0x216] as *mut u8) = 1;
        *(&mut v20[0x218] as *mut u64) = 0;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v35 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x50,8) as *mut u64;
        a1 = v20;
        if v35 != core::ptr::null_mut__ {
          *v35 = 1;
          v35[1] = 1;
          v35[2] = v7 as u64;
          v35[3] = CONCAT71(v68,v67);
          v35[4] = v17 as u64;
          v35[5] = v69 as u64;
          *(&mut v35[6] as *mut [u8; 16]) = v70._0_16_;
          v35[8] = v71._0_8_;
          v35[9] = v71._8_8_;
          v13[0] = 2;
          v30 = 0x18;
          v31 = _connection_indicatorconnection_indicator_triggera_sequencelayoutTooBiglenBadOffsetmsgCustomIORightTimelineId_;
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
          if 0x19 <= v8[0] {
            v18 = *v14[0];
            *v14[0] = v18 + -1;
            LORelease();
            if v18 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v14);
            }
          }
          if 0x19 <= v9[0] {
            v18 = *v15[0];
            *v15[0] = v18 + -1;
            LORelease();
            if v18 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v15);
            }
          }
          if (v24 != 0xff && (0x19 <= v24)) {
            v18 = *v16[0];
            *v16[0] = v18 + -1;
            LORelease();
            if v18 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v16);
            }
          }
          return;
        }
      }
      else {
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18);
// label_10090343c:
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x870);
      }
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x50);
      v18 = v21;
// label_100903454:
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(&mut v10,v18,0x2e,1,1);
    }
  }
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,4,_delta_app::cloud_session::CloudSession_,0x26,s_109536968);
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,4,_thread_view::ThreadViewdelta_common::network_status::NetworkStatusdelta_app::cloud_session::CloudSession_,0x17,s_109536968);
}
