// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::JoinThreadFailure>::error_report
// Address: 0x100c6760c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs_Cs8hsSsqM5tuH_9delta_appNtB4_17JoinThreadFailure12error_report(char a0[16],unsigned long *******a1,unsigned long *******a2,unsigned long *******a3,long *a4,unsigned long a5) // return-dupe x3, return-dupe x2, return-dupe
{
  unsigned char v1; // stack - 0x1a0 | w20
  unsigned char v2; // w8
  char v3 [16]; // q0 | stack - 0x1d0 | stack - 0x60
  unsigned long ******v4; // sp | x8
  unsigned long ******v5; // sp | x8
  unsigned long ******v6 [2]; // stack - 0x1f0
  unsigned long *******v7; // stack - 0x190 | x8
  unsigned long v8 [238]; // stack - 0x1960
  unsigned long ******v9; // sp
  unsigned long ******v10; // sp | x8
  unsigned long ******v11; // sp | x8
  unsigned long ******v12; // sp | x8
  unsigned long ******v13; // sp | x8
  unsigned long ******v14; // sp | x8
  bool v15; // tmpzr | zr
  unsigned long ****v16; // tmp_ldxn | x9
  long v17; // tmp_ldxn | x8
  unsigned long *******v18; // stack - 0x198 | x0 | x1 | x19 | x24 | x8
  unsigned long *v19; // x0 | x1 | x24 | x26
  unsigned long *v20; // x0
  unsigned long v21; // d1 | x1
  unsigned long *******v22; // sp | stack - 0x190 | stack - 0x198 | x0 | x19 | x24 | x8
  unsigned long *******v23; // stack - 0x1c8 | stack - 0x50 | x8 | x9
  unsigned long ******v24; // d1 | sp | x25 | x8
  unsigned long *******v25; // x9
  unsigned long *****v26; // x9
  unsigned long ******v27; // q1 | sp | x26 | x9
  char (*v28)[16]; // stack - 0x1a0 | x0 | x20 | x26
  unsigned long *******v29; // x2 | x21
  unsigned long *******v30; // x22
  long *v31; // x23 | x3
  unsigned long *******v32; // stack - 0x198 | x0 | x19 | x24 | x8
  char (*v33)[16]; // x25
  char (*v34)[16]; // x26
  unsigned long ******v35; // x27
  unsigned long ******v36; // x28
  long v37; // x28
  unsigned long *******v38; // x29
  char v39 [16]; // q1
  unsigned long v40; // q1
  unsigned long v41; // d2
  char v42 [16]; // q2
  unsigned long v43; // q2
  char v44 [16]; // q4
  long v45; // d8
  char v46 [16]; // q0 | x1:x0
  unsigned long v47; // stack - 0x11f0
  unsigned long ******v48; // stack - 0x1d8
  unsigned long v49; // stack - 0x1d0
  unsigned long *******v50; // stack - 0x1c8 | x8
  long v51; // stack - 0xe0 | x8
  long v52; // stack - 0xd8 | x8
  long v53; // stack - 0xd0 | x22
  char v54 [32]; // d0 | q0 | stack - 0x60
  
  v9 = (unsigned long ******)v6;
  v1 = *(unsigned char *)&a2[1];
  v28 = (char (*)[16])(unsigned long)v1;
  v2 = v1 - 10;
  v15 = v1 == 9;
  if (v1 <= 9)
    v2 = 5;
  v22 = (unsigned long *******)(unsigned long)v2;
  v25 = &dat_1078063c8;
  v24 = (unsigned long ******)v6;
  v27 = (unsigned long ******)v6;
  v10 = (unsigned long ******)v6;
  v11 = (unsigned long ******)v6;
  v12 = (unsigned long ******)v6;
  v4 = (unsigned long ******)v6;
  v13 = (unsigned long ******)v6;
  v14 = (unsigned long ******)v6;
  v5 = (unsigned long ******)v6;
  v18 = a1;
  v23 = v22;
  v38 = (unsigned long *******)&Stackfffffffffffffff0;
  switch(v2) {
    default:
      v25 = (unsigned long *******)0x107809000;
      goto label_100c6765c;
    case 1:
      v18 = &a2[2];
      goto label_100c677e8;
    case 2:
      v18 = &dat_107809e6b;
      a3 = (unsigned long *******)0x109551858;
      v22 = (unsigned long *******)&v7;
      goto label_100c67708;
    case 3:
    case 0x28:
      goto label_100c67740;
    case 4:
      v18 = &dat_107809f18;
      a3 = (unsigned long *******)0x109551888;
      goto label_100c676a4;
    case 5:
    case 0xf3:
      v29 = (unsigned long *******)&v7;
      goto label_100c67808;
    case 6:
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8hsSsqM5tuH_9delta_app(&v7,0x107809f85,0x33,0x1095518a0);
      v18 = (unsigned long *******)0x107809000;
      v18 = &v18[0x1f7]; // return-dupe
      v22 = (unsigned long *******)&Stackfffffffffffffe28;
      v21 = 0x2d;
      __RNvXs2_NtNtCsiplOEWqr4uH_10serde_json5value4fromNtB7_5ValueINtNtCs8Mbv00yxnRz_4core7convert4FromReE4from(v22,v18,v21);
      __RNvMCs5yj3heXl1W2_12delta_commonNtB2_11ErrorReport24with_diagnostic_metadata(a1,&v7,"issue_codeCheck for Updates",10,&Stackfffffffffffffe28);
      return;
    case 7:
      v22 = a1;
      goto label_100c677d0;
    case 8:
    case 0x2c:
    case 0x32:
    case 0x6a:
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8hsSsqM5tuH_9delta_app(&v7,0x107809fe5,0x31,0x1095518b8);
      v18 = &dat_10780a016;
      v22 = (unsigned long *******)&Stackfffffffffffffe28;
      v21 = 0x27; // return-dupe
      __RNvXs2_NtNtCsiplOEWqr4uH_10serde_json5value4fromNtB7_5ValueINtNtCs8Mbv00yxnRz_4core7convert4FromReE4from(v22,v18,v21);
      __RNvMCs5yj3heXl1W2_12delta_commonNtB2_11ErrorReport24with_diagnostic_metadata(a1,&v7,"issue_codeCheck for Updates",10,&Stackfffffffffffffe28);
      return;
    case 0x25:
    case 0x2f:
    case 0x31:
    case 0x43:
    case 0x65:
    case 0x69:
    case 0x79:
    case 0x7b:
    case 0x81:
    case 0x83:
    case 0x89:
label_100c67668:
      a1 = &a2[2];
      goto label_100c6766c;
    case 9:
      v18 = &dat_10780a000;
      goto label_100c676c8;
    case 10:
    case 0xc:
    case 0xe:
    case 0x10:
    case 0x50:
    case 0x52:
      goto label_100c67898;
    case 0xb:
    case 0xd:
    case 0xf:
    case 0x11:
    case 0x51:
    case 0x53:
label_100c6767c:
      goto label_100c67680;
    case 0x14:
label_100c676b0:
      v18 = &dat_107809f60;
      goto label_100c676b8;
    case 0x15:
    case 0x17:
    case 0x1d:
    case 0x1f:
    case 0x37:
    case 0x39:
    case 0x55:
    case 0x5f:
    case 0x77:
    case 0x7d:
    case 0x7f:
    case 0xdc:
label_100c67660:
      a4 = (long *)0x107809000;
      goto label_100c67664;
    case 0x16:
      goto label_100c676e4;
    case 0x18:
      while( true ) {
        v11 = v5;
        __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow25preferred_worktree_branch(&v38[-0x1e],a2,a3,&((char *)v11)[0x10],v30);
        if (v38[-0x1e] != (unsigned long ******)0xffffffffffffffff) { // branch-flip
          __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&((char *)v11)[0x10],&v38[-0x1e]);
          v24 = v38[-0x1b];
          v26 = *v24;
          *v24 = (unsigned long *****)((long)v26 + 1);
          if ((unsigned long *****)0xffffffffffffffff <= v26) {
            (*(void *)SoftwareBreakpoint(1,0x100c67d04))(); // jump-as-call, return-dupe
            return;
          }
          ((unsigned long *******)v11)[5] = v24;
          v24 = ((unsigned long *******)v11)[4];
          v27 = ((unsigned long *******)v11)[5];
          *(char (*)[16])&v38[-0x1a] = *(char (*)[16])((long)v11 + 0x10);
          v38[-0x18] = v24;
          v38[-0x17] = v27;
        }
        else {
          v38[-0x1a] = (unsigned long ******)0xffffffffffffffff;
        }
        __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow18default_head_fetch(&((char *)v11)[0x10],v32,&v38[-0x20],&v38[-0x1a],0,v31);
        v24 = v32[0x120];
        v16 = *v24[2];
        *v24[2] = (unsigned long ****)((long)v16 + 1);
        if ((long)v16 < 0) {
          (*(void *)SoftwareBreakpoint(1,0x100c67d04))();
          return;
        }
        v27 = (unsigned long ******)v24[2];
        v38[-0x1a] = (unsigned long ******)0x2;
        v38[-0x11] = v27;
        *(char (*)[16])&v38[-0x10] = *(char (*)[16])&v38[-0x20];
        v46 = __RINvMsa_NtCsd3o7nXBhynO_6thread9worktreesNtB8_6Thread34add_worktree_with_preferred_branchNCNvMse_Cs8hsSsqM5tuH_9delta_appNtB1x_11DeltaWindow18default_head_fetchs0_0INtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB2H_6future6future6Futurep6OutputINtNtB2H_6result6ResultINtNtB2H_6option6OptionNtNtCs3D23YHuNlAj_7deltadb3git12FetchOutcomeENtCs6SvTSpOxgPN_6anyhow5ErrorEEL_EENCNvMs_NtB1x_15thread_creationB1V_21register_agent_threads_0NCNCB6p_s_00EB1x_(v29,&v24[3],&v38[-0x20],&v38[-0x1a],&v38[-0x1e],&((char *)v11)[0x10],&v38[-0x11]);
        v19 = SUB168(v46,8);
        if ((void *)*v19)
          (*(void *)*v19)(SUB168(v46,0));
        if (v19[1])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(SUB168(v46,0),v19[1],v19[2]);
        v38[-0x1a] = v36;
        v33 = ((char (**)[16])v11)[0x2d7];
        v28 = ((char (**)[16])v11)[0x2d6];
        v12 = v11;
        if (v28 == v33) break;
label_100c67a0c:
        while( true ) {
          *(char (*)[16])((long)v12 + 0x10) = *v28;
          v4 = v12;
          v34 = &v28[1];
          if (__RNvXs1_NtNtNtCs8Mbv00yxnRz_4core3ops8function5implsQNCNvMs_NtCs8hsSsqM5tuH_9delta_app15thread_creationNtBX_11DeltaWindow21register_agent_thread0INtB7_5FnMutTRNtNtCs3D23YHuNlAj_7deltadb5delta17LocalRepositoryIdEE8call_mutBX_(&v38[-0x1a],&((char *)v12)[0x10]) & 1) break;
label_100c67a28:
          v28 = v34;
          v11 = v4;
          v12 = v11;
          if (v28 == v33) goto label_100c67b4c;
        }
        ((char (**)[16])v12)[0x2d6] = &v28[1];
        *(unsigned __int128 *)v3 = *v28;
        v13 = v12;
label_100c67a40:
        *(char (*)[16])&v38[-0x20] = *(unsigned __int128 *)v3;
        *(char (*)[16])((long)v13 + 0x10) = *(unsigned __int128 *)v3;
        a2 = (unsigned long *******)(unsigned long)*(unsigned int *)&v32[0x12a];
        v14 = v13;
label_100c67a4c:
        a3 = (unsigned long *******)(unsigned long)((unsigned int *)v32)[0x255];
        v5 = v14;
      }
      goto label_100c67b4c;
    case 0x1b:
    case 0x23:
    case 0x27:
    case 0x49:
    case 0x59:
    case 0x5b:
    case 99:
    case 0x67:
    case 0x6d:
    case 0x73:
    case 0x85:
    case 0x87:
label_100c6765c:
      v25 = (unsigned long *******)((long)v25 + 0xe42);
      goto label_100c67660;
    case 0x1c:
      v18 = (unsigned long *******)((long)v18 + 0xe89); // return-dupe
      v22 = (unsigned long *******)&Stackfffffffffffffe28;
      v21 = 0x1e;
      break;
    case 0x1e:
    case 0x24:
label_100c67680:
      goto label_100c67688;
    case 0x20:
      goto label_100c67980;
    case 0x22:
      goto label_100c679c8;
    case 0x26:
    case 0x91:
    case 0x94:
    case 0x9c:
    case 0xa3:
    case 0xa6:
    case 0xaa:
    case 0xb2:
    case 0xb4:
    case 200:
    case 0xcc:
    case 0xd3:
    case 0xda:
    case 0xde:
    case 0xe0:
    case 0xe5:
    case 0xeb:
    case 0xef:
    case 0xf4:
    case 0xfc:
    case 0xff:
      goto label_100c676d8;
    case 0x29:
    case 0x2b:
    case 0x33:
    case 0x35:
    case 0x3f:
    case 0x41:
    case 0x47:
label_100c6766c:
      a2 = v25;
      goto label_100c67674;
    case 0x2a:
      return;
    case 0x2e:
    case 0x88:
      v21 = 0x27;
      break;
    case 0x30:
    case 0x40:
      return;
    case 0x34:
      goto label_100c67a28;
    case 0x36:
      goto label_100c67a00;
    case 0x38:
label_100c67768:
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(&v7,v6,0x109551870);
      v18 = &dat_107809efb;
label_100c67784:
      __RNvXs2_NtNtCsiplOEWqr4uH_10serde_json5value4fromNtB7_5ValueINtNtCs8Mbv00yxnRz_4core7convert4FromReE4from(&Stackfffffffffffffe28,v18,0x1d);
      __RNvMCs5yj3heXl1W2_12delta_commonNtB2_11ErrorReport24with_diagnostic_metadata(a1,&v7,"issue_codeCheck for Updates",10,&Stackfffffffffffffe28);
      *(char *)&a1[0x25] = 0;
      return;
    case 0x3a:
label_100c6775c:
      a2 = (unsigned long *******)&v7;
      v22 = v6;
      goto label_100c67764;
    case 0x3c:
      return;
    case 0x3e:
      goto label_100c67934;
    case 0x42:
      goto label_100c67a40;
    case 0x44:
    case 0x54:
      goto label_100c679d8;
    case 0x45:
    case 0x61:
    case 0x6f:
    case 0x78:
label_100c67664:
      a4 = (long *)((long)a4 + 0xe59);
      goto label_100c67668;
    case 0x46:
label_100c67708:
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8hsSsqM5tuH_9delta_app(v22,v18,0x1e,a3);
      v18 = (unsigned long *******)0x107809000;
      v18 = (unsigned long *******)((long)v18 + 0xe89);
      v22 = (unsigned long *******)&Stackfffffffffffffe28;
      v21 = 0x1e;
      __RNvXs2_NtNtCsiplOEWqr4uH_10serde_json5value4fromNtB7_5ValueINtNtCs8Mbv00yxnRz_4core7convert4FromReE4from(v22,v18,v21);
      __RNvMCs5yj3heXl1W2_12delta_commonNtB2_11ErrorReport24with_diagnostic_metadata(a1,&v7,"issue_codeCheck for Updates",10,&Stackfffffffffffffe28);
      return;
    case 0x1a:
label_100c67980:
      v38 = (unsigned long *******)&v7;
      v47 = 0;
      v9 = (unsigned long *)v8;
      v8[0] = 0;
      v7 = (unsigned long *******)&Stackfffffffffffffff0;
label_100c679a4:
      ((unsigned long ********)v9)[1] = v22;
      v30 = &a3[0x284];
      v15 = a3[0x297] == (unsigned long ******)0xffffffffffffffff;
      v24 = v9;
      v18 = a2;
      v29 = a3;
      v31 = a4;
      v32 = a1;
label_100c679c8:
      if (!v15) {
        a2 = (unsigned long *******)v29[0x298];
        a3 = (unsigned long *******)v29[0x299];
        a1 = &v29[2];
        v27 = v24;
label_100c679d8:
        v24 = v27;
        __RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updateuNCINvMsF_BR_NtBR_6Thread8set_nameReE0ECs8hsSsqM5tuH_9delta_app(a1,a2,a3);
      }
      v28 = (char (*)[16])v18[1];
      v35 = v18[2];
      v33 = &v28[(long)v35];
      ((char (**)[16])v24)[0x2d6] = v28;
      v10 = v24;
      goto label_100c679e8;
    case 0x48:
label_100c676a4:
      v22 = (unsigned long *******)&v7;
      a2 = (unsigned long *******)0x48;
      goto label_100c676ac;
    case 0x4a:
    case 0x84:
      goto label_100c67830;
    case 0x4c:
label_100c67688:
label_100c6768c:
      __RNvNtCs5yj3heXl1W2_12delta_common13error_reports25connectivity_error_report(a1,a2,a3,a4,a5); // tail-call
      return;
    case 0x58:
      goto label_100c67860;
    case 0x5a:
      goto label_100c679a4;
    case 0x5c:
      return;
    case 0x5e:
      goto label_100c67a0c;
    case 0x60:
      return;
    case 0x62:
      goto label_100c679e8;
    case 100:
      goto label_100c67784;
    case 0x66:
label_100c6774c:
      v18 = &dat_107809ec0;
      v7 = v22;
      goto label_100c6775c;
    case 0x68:
label_100c676ac:
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8hsSsqM5tuH_9delta_app(v22,v18,a2,a3);
      goto label_100c676b0;
    case 0x6c:
label_100c67674:
      a3 = (unsigned long *******)0x17;
      a5 = 0x12;
      goto label_100c6767c;
    case 0x6e:
    case 0x90:
    case 0xa2:
    case 0xb0:
    case 0xb9:
    case 199:
    case 0xcd:
    case 0xd9:
    case 0xea:
    case 0xfa:
label_100c677e8:
      v22 = a1;
      goto label_100c677ec;
    case 0x70:
    case 0xc9:
    case 0xec:
      goto label_100c67810;
    case 0x72:
      goto label_100c678b4;
    case 0x74:
    case 0x80:
label_100c677d0:
      goto label_100c677d4;
    case 0x76:
      goto label_100c67854;
    case 0x7a:
      goto label_100c6781c;
    case 0x7c:
      goto label_100c67968;
    case 0x7e:
      goto label_100c67a4c;
    case 0x82:
      v18 = &v18[0x1f7];
      v22 = (unsigned long *******)&Stackfffffffffffffe28;
      v21 = 0x2d;
      break;
    case 0x86:
    case 0x9e:
    case 0xd5:
    case 0xf6:
label_100c677f8:
label_100c677fc:
      __RNvNtCs5yj3heXl1W2_12delta_common13error_reports33shared_thread_lookup_error_report(v22,v18); // tail-call
      return;
    case 0x8a:
      v21 = 0x25; // return-dupe
      break;
    case 0x8b:
    case 0xa7:
      goto label_100c677f8; // return-dupe
    case 0x8c:
    case 0x99:
    case 0xa1:
    case 0xaf:
    case 0xbd:
    case 0xbf:
    case 0xd8:
    case 0xf1:
    case 0xf9:
    case 0xfd:
      goto label_100c677dc;
    case 0x8d:
      goto label_100c677fc;
    case 0x8e:
    case 0xad:
    case 0xbb:
    case 0xc6:
    case 0xcf:
    case 0xe9:
label_100c67808:
      v22 = (unsigned long *******)&v7;
      goto label_100c6780c;
    case 0x8f:
    case 0x97:
    case 0x9b:
    case 0xa0:
    case 0xac:
    case 0xba:
    case 0xce:
    case 0xd0:
    case 0xd2:
    case 0xd7:
    case 0xf8:
label_100c677ec:
      __RNvNtCs5yj3heXl1W2_12delta_common13error_reports33shared_thread_lookup_error_report(v22,v18);
      return;
    case 0x92:
    case 0x9d:
    case 0xbc:
    case 0xcb:
    case 0xd1:
    case 0xd4:
    case 0xee:
    case 0xf5:
      goto label_100c67828;
    case 0x93:
    case 0xa8:
    case 0xae:
    case 0xc4:
    case 0xca:
    case 0xe7:
    case 0xed:
      goto label_100c67814;
    case 0x95:
    case 0x98:
    case 0xc0:
    case 0xc1:
      goto label_100c67818;
    case 0x96:
    case 0x9a:
    case 0x9f:
    case 0xa9:
    case 0xab:
    case 0xd6:
    case 0xf2:
    case 0xf7:
      goto label_100c67820;
    case 0xa4:
    case 0xdb:
      return;
    case 0xa5:
      goto label_100c6768c;
    case 0xb1:
    case 0xdd:
label_100c67740:
      v22 = (unsigned long *******)&Stackfffffffffffffe28;
      goto label_100c6774c;
    case 0xb3:
    case 0xdf:
      return;
    case 0xb6:
    case 0xe2:
      goto label_100c67858;
    case 0xb7:
    case 0xe3:
      goto label_100c677d8;
    case 0xbe:
      goto label_100c677d4;
    case 0xc2:
label_100c676b8:
      v22 = (unsigned long *******)&Stackfffffffffffffe28;
      v21 = 0x25;
      __RNvXs2_NtNtCsiplOEWqr4uH_10serde_json5value4fromNtB7_5ValueINtNtCs8Mbv00yxnRz_4core7convert4FromReE4from(v22,v18,v21);
      __RNvMCs5yj3heXl1W2_12delta_commonNtB2_11ErrorReport24with_diagnostic_metadata(a1,&v7,"issue_codeCheck for Updates",10,&Stackfffffffffffffe28);
      return;
    case 0x4e:
label_100c676c8:
      v18 = (unsigned long *******)((long)v18 + 0x3d);
      a3 = (unsigned long *******)0x1095518d0;
      v22 = (unsigned long *******)&v7;
      goto label_100c676d8;
    case 0xc3:
    case 0xe6:
label_100c67764:
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v22,v18,a2);
      goto label_100c67768;
    case 0xc5:
    case 0xe8:
      goto label_100c6782c;
    case 0xf0:
      goto label_100c6780c;
    case 0xfb:
    case 0xfe:
      goto label_100c67824;
    
  }
label_100c67930:
  __RNvXs2_NtNtCsiplOEWqr4uH_10serde_json5value4fromNtB7_5ValueINtNtCs8Mbv00yxnRz_4core7convert4FromReE4from(v22,v18,v21);
label_100c67934:
  __RNvMCs5yj3heXl1W2_12delta_commonNtB2_11ErrorReport24with_diagnostic_metadata(a1,&v7,"issue_codeCheck for Updates",10,&Stackfffffffffffffe28);
  return;
label_100c679e8:
  ((char (**)[16])v10)[0x2d7] = v33;
  v36 = &((unsigned long ******)v10)[0x2d8];
  ((unsigned long ********)v10)[0x2d8] = v30;
  ((unsigned long ********)v10)[0x2d9] = v29;
  v11 = v10;
  goto label_100c67a00;
label_100c676d8:
  __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8hsSsqM5tuH_9delta_app(v22,v18,0x2f,a3);
  v18 = &dat_10780a000;
  v18 = (unsigned long *******)((long)v18 + 0x6c); // return-dupe
  v22 = (unsigned long *******)&Stackfffffffffffffe28;
  v21 = 0x20;
  __RNvXs2_NtNtCsiplOEWqr4uH_10serde_json5value4fromNtB7_5ValueINtNtCs8Mbv00yxnRz_4core7convert4FromReE4from(v22,v18,v21);
  __RNvMCs5yj3heXl1W2_12delta_commonNtB2_11ErrorReport24with_diagnostic_metadata(a1,&v7,"issue_codeCheck for Updates",10,&Stackfffffffffffffe28);
  return;
label_100c676e4:
  v18 = (unsigned long *******)((long)v18 + 0x6c);
  v22 = (unsigned long *******)&Stackfffffffffffffe28;
  v21 = 0x20;
  goto label_100c67930;
label_100c677d4:
  goto label_100c677d8;
label_100c6780c:
  v18 = a2;
  goto label_100c67810;
label_100c67810:
  __RNvNtCs5yj3heXl1W2_12delta_common13error_reports24thread_load_error_report(v22,v18);
  goto label_100c67814;
label_100c67820:
  v18 = (unsigned long *******)((long)v18 + 0xb5a);
  goto label_100c67824;
label_100c67824:
  v22 = (unsigned long *******)&Stackfffffffffffffe28;
  goto label_100c67828;
label_100c67828:
  a2 = (unsigned long *******)0x11;
  goto label_100c6782c;
label_100c6782c:
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v22,v18,a2);
  goto label_100c67830;
label_100c67830:
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v28 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8);
  if (!v28) {
label_100c67968:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  *(unsigned long ******)*v28 = (unsigned long *****)0x1;
  ((unsigned long ******)*v28)[1] = (unsigned long *****)0x1;
  goto label_100c67854;
label_100c67854:
  *(unsigned long *)&v3[8] = v49;
  *(unsigned long *)v3 = (unsigned long)v48;
  goto label_100c67858;
label_100c67858:
  v23 = v50;
  memcpy(&v54,&v3,0x10);
  goto label_100c67860;
label_100c67860:
  if (v53 == v51)
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs5yj3heXl1W2_12delta_common10SuggestionE8grow_oneBO_(&v29[0x16]);
  v22 = (unsigned long *******)(v52 + v53 * 0x28);
  *v22 = (unsigned long ******)*(unsigned long *)v54;
  v22[1] = (unsigned long ******)*(unsigned long *)&v54[8];
  v22[2] = (unsigned long ******)v23;
  v22[3] = (unsigned long ******)v28;
  goto label_100c67898;
label_100c67898:
  v22[4] = (unsigned long ******)0x109506098;
  goto label_100c678ac;
label_100c677d8:
label_100c677dc:
  __RNvNtCs5yj3heXl1W2_12delta_common13error_reports35unregistered_repository_join_report(v22); // tail-call
  return;
label_100c67a00:
  v38[-0x1a] = v36;
  v30 = (unsigned long *******)*v31;
  v12 = v11;
  if (v35) goto label_100c67a0c;
label_100c67b4c:
  v38[-0x1e] = (unsigned long ******)v29;
  v38[-0x1a] = (unsigned long ******)0xffffffffffffffff;
  ((unsigned long ********)v11)[2] = &v38[-0x1e];
  ((unsigned long ********)v11)[3] = &v32[0x126];
  ((unsigned long ********)v11)[4] = &v38[-0x1a];
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v30,&v32[0x126],"delta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogdelta_app::native_thread_view::worktree_mounts::WorktreeMounts",0x1f,&((char *)v11)[0x10],0x10954b140);
  v24 = v38[-0x1a];
  if (v24 != (unsigned long ******)0xffffffffffffffff) {
    v27 = v38[-0x19];
    v45 = v31[1];
    v37 = v31[2];
    if ((v37 != -1) && (v17 = *(long *)(v37 + 8), *(long *)(v37 + 8) = v17 + 1, v17 < 0)) {
      (*(void *)SoftwareBreakpoint(1,0x100c67d04))();
      return;
    }
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(&((char *)v11)[0x1648],v30,0x1095518e8);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v19 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x150,8);
    if (v19) { // branch-flip
      v19[2] = v45;
      v46 = *(char (*)[16])&v31[3];
      v21 = ((unsigned long *)v11)[0x2d1];
      v40 = ((unsigned long *)v11)[0x2d2];
      v41 = ((unsigned long *)v11)[0x2d3];
      v43 = ((unsigned long *)v11)[0x2d4];
      v44 = *(char (*)[16])((long)v11 + 0x1668);
      *(char (*)[16])&v19[0xc] = *(char (*)[16])((long)v11 + 0x1678);
      v19[0xe] = v21;
      v19[0xf] = v40;
      v19[0x10] = v41;
      v19[0x11] = v43;
      v39 = *(char (*)[16])((long)v11 + 0x1648);
      v42 = *(char (*)[16])((long)v11 + 0x1658);
      *(char (*)[16])&v19[4] = v46;
      *(char (*)[16])&v19[6] = v39;
      *v19 = (unsigned long)v24;
      v19[1] = (unsigned long)v27;
      v19[3] = v37;
      v19[0x12] = ((unsigned long *)v11)[0x2d5];
      *(char (*)[16])&v19[8] = v42;
      *(char (*)[16])&v19[10] = v44;
      *(char *)&v19[0x29] = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v20 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8);
      if (v20) {
        *v20 = (unsigned long)v19;
        v20[1] = 0x109547060;
        __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputINtNtB17_6result6ResultuNtNtCsjRfj4QlNGuc_5tools13create_thread22CreateThreadStartErrorEEL_EEECs8hsSsqM5tuH_9delta_app(&v38[-0x1a],&v30[0x53],v20,0x109547080,0x1095518e8);
        if (*(char *)&v29[0x2b7] == '\xff') {
          ((unsigned long *******)v11)[2] = v35;
          __RINvCscGBhQFTJiu4_15delta_telemetry10emit_eventNtNtNtB2_6events15thread_activity18ThreadCreatedEventNCNvMs_NtCs8hsSsqM5tuH_9delta_app15thread_creationNtB1J_11DeltaWindow18begin_agent_threads_0EB1J_(v29,&((char *)v11)[0x10]);
        }
        memcpy(&((char *)v11)[0x10],v29,0x1638);
        __RINvNtCs9gzNNEMJy83_12delta_runner13agent_threads18start_agent_threadNtNtCs8hsSsqM5tuH_9delta_app15thread_creation21WindowAgentThreadHostEB19_(((unsigned long *)v11)[1],v18,&((char *)v11)[0x10],&v38[-0x1a],v30);
        return;
      }
    }
    else {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x150);
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
  }
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109547e10);
  (*(void *)SoftwareBreakpoint(1,0x100c67d04))();
  return;
label_100c67814:
  v15 = v1 == 2;
label_100c67818:
  if (v15) {
label_100c6781c:
    v18 = (unsigned long *******)0x107809000;
    goto label_100c67820;
  }
label_100c678ac:
  a2 = (unsigned long *******)&v7;
label_100c678b4:
  memcpy(a1,a2,0x130);
  return;
}
