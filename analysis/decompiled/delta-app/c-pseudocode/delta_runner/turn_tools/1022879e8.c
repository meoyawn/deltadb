// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_runner::turn_tools::turn_tool_definitions
// Address: 0x1022879e8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs9gzNNEMJy83_12delta_runner10turn_tools21turn_tool_definitions(char (*a0)[16],unsigned long a1,unsigned long a2,long a3,unsigned long a4) // return-dupe x2
{
  unsigned int v1; // w8
  int v2; // w8
  char v3; // w9
  char v4 [16]; // q0 | x1:x0
  char v5 [16]; // q0 | stack - 0x60 | stack - 0x68 | x8
  bool v6; // tmp
  int *v7; // stack - 0xa0 | x22
  int *v8; // stack - 0x98 | stack - 0xa0 | x1 | x20 | x22
  unsigned long v9; // stack - 0x80 | x8 | x9
  unsigned long v10; // stack - 0x68
  long v11; // x0 | x12 | x13 | x22 | x9
  unsigned long v12; // stack - 0x70 | x21 | x8
  long v13; // x12 | x13 | x22 | x9
  char (*v14)[16]; // x10
  long *v15; // x11 | x12
  char (*v16)[16]; // stack - 0x78 | x10 | x23 | x9
  int *v17; // stack - 0x98 | x0 | x20
  int *v18; // stack - 0x90 | stack - 0xa0 | x22 | x8
  int *v19; // stack - 0x88 | x4
  char (*v20)[16]; // stack - 0x78 | x8 | x9
  unsigned long v21; // stack - 0x70 | x13 | x21 | x8
  long v22; // stack - 0x60 | x8
  long v23; // stack - 0x58 | x8
  
  if (a3) { // branch-flip
    if (__RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread17is_welcome_thread(a3) & 1) {
      __RNvMsd_CsjRfj4QlNGuc_5toolsNtB5_12ToolRegistry11definitions(&v8,a1);
      v7 = v8;
      v19 = &v17[(long)v18 * 0x1e];
      v8 = v17;
      v18 = v7;
      *(unsigned __int128 *)v4 = __RINvXs4_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB6_8IntoIterNtCsdNV5Aq88hmr_5agent14ToolDefinitionENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator8try_foldINtNtB8_13in_place_drop11InPlaceDropBX_ENCINvNtNtB1G_8adapters6filter15filter_try_foldBX_B2E_INtNtB1I_6result6ResultB2E_zENCNvNtCs9gzNNEMJy83_12delta_runner10turn_tools21turn_tool_definitions0NCINvNtB8_16in_place_collect24write_in_place_with_dropBX_E0E0B49_EB4I_(&v8,v17,v17,&v9);
      __RNvMs0_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtCsdNV5Aq88hmr_5agent14ToolDefinitionE32forget_allocation_drop_remainingCs9gzNNEMJy83_12delta_runner(&v8);
      *(int **)*a0 = v7;
      *(int **)&(*a0)[8] = v17;
      *(unsigned long *)a0[1] = ((unsigned long)(SUB168(*(unsigned __int128 *)v4,8) - (long)v17) >> 3) * -0x1111111111111111;
      __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtCsdNV5Aq88hmr_5agent14ToolDefinitionENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs9gzNNEMJy83_12delta_runner(&v8);
      return;
    }
    __RNvNtCs9gzNNEMJy83_12delta_runner10turn_tools28visible_tool_names_for_model(&v9,a2,a4);
    __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread16agent_profile_id(&v8,a3);
    if ((v8 == (int *)0xffffffffffffffff) || (v18 != (int *)0x5)) {
      if ((v8 != (int *)0xffffffffffffffff) && (v8))
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,v8,1);
      goto label_102287b98;
    }
    v2 = *v17;
    v3 = *(char *)&v17[1];
    if (v8)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,v8,1);
    if (v2 != 0x756f6373 || v3 != 't') goto label_102287b98;
    if (v21) {
      v12 = 0;
      v16 = v20;
label_102287b3c:
      v14 = &v16[1];
      if (*(long *)&(*v16)[8] != 0xd) goto label_102287b2c;
      if (**(long **)*v16 != CONCAT35(s_107e027ea._5_3_,s_107e027ea._0_5_) || *(long *)((long)*(long **)*v16 + 5) != CONCAT53(s_107e027ea._8_5_,s_107e027ea._5_3_)) goto label_102287b2c;
      if (v12 + 1 < v21) {
        v11 = ~v12 + v21;
        do {
          if ((*(long *)&(*v14)[8] != 0xd) || (**(long **)*v14 != CONCAT35(s_107e027ea._5_3_,s_107e027ea._0_5_) || *(long *)((long)*(long **)*v14 + 5) != CONCAT53(s_107e027ea._8_5_,s_107e027ea._5_3_))) {
            v20[v12] = *v14;
            v12 += 1;
          }
          v14 = &v14[1];
          v11 -= 1;
        } while (v11);
      }
      v6 = 1;
      v21 = v12;
      goto label_102287b9c;
    }
label_102287ec0:
    v6 = 1;
  }
  else {
    __RNvNtCs9gzNNEMJy83_12delta_runner10turn_tools28visible_tool_names_for_model(&v9,a2,a4);
label_102287b98:
    v6 = 0;
  }
label_102287b9c:
  if ((__RINvMsd_CsjRfj4QlNGuc_5toolsNtB6_12ToolRegistry3getNtNtB6_9subagents17SpawnSubagentToolECs9gzNNEMJy83_12delta_runner(a1)) && (v12 = v21, (a4 & 0xff) == 1)) {
    if (v21 == v9)
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecReE8grow_oneCsvumYCqu5Ni_7similar(&v9);
    *(char **)v20[v12] = "spawn_subagentlist_subagent_modelscreate_threadshould report back herebelongs under this threadread_filedelta_threadskilllist_directorydelta_settingsmerge_worktreesedit_fileapply_patchfetchweb_searchsend_agent_messageline numbers are 1-basedlines";
    *(unsigned long *)&v20[v12][8] = 0xe;
    v12 += 1;
  }
  else {
    v11 = __RINvMsd_CsjRfj4QlNGuc_5toolsNtB6_12ToolRegistry3getNtNtB6_13create_thread18SpawnSubthreadToolECs9gzNNEMJy83_12delta_runner(a1);
    v12 = v21;
    if (v11) {
      v1 = (unsigned int)a4 & 0xff;
      if (v1 != 3) { // branch-flip
        if (v1 == 1) {
label_102287c80:
          if (v21 == v9)
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecReE8grow_oneCsvumYCqu5Ni_7similar(&v9);
          *(unsigned long *)v20[v12] = 0x107e02d91;
          *(unsigned long *)&v20[v12][8] = 0xf;
          v12 += 1;
        }
      }
      else if (a4 >> 0x20 & 1) goto label_102287c80;
    }
  }
  v21 = v12;
  if (v6)
    __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecReE6retainNCNvNtCs9gzNNEMJy83_12delta_runner10turn_tools21turn_tool_definitionss0_0EBV_(&v9);
  else if (v12) {
    v13 = v12 << 4;
    v15 = (long *)&(*v20)[8];
    v11 = v13;
    do {
      if ((*v15 == 0xe) && (*(long *)v15[-1] == 0x75735f6e77617073 && *(long *)(v15[-1] + 6) == 0x746e656761627573)) goto label_102287d08;
      v15 = &v15[2];
      v11 -= 0x10;
    } while (v11);
    v15 = (long *)&(*v20)[8];
    do {
      if ((*v15 == 0xf) && (*(long *)v15[-1] == 0x75735f6e77617073 && *(long *)(v15[-1] + 7) == 0x6461657268746275)) goto label_102287d08;
      v15 = &v15[2];
      v13 -= 0x10;
    } while (v13);
  }
label_102287d50:
  __RNvMsd_CsjRfj4QlNGuc_5toolsNtB5_12ToolRegistry11definitions(&v10,a1);
  __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCsdNV5Aq88hmr_5agent14ToolDefinitionE6retainNCNvNtCs9gzNNEMJy83_12delta_runner10turn_tools21turn_tool_definitionss1_0EB1v_(&v10,&v9,a1);
  if (v23) {
    v13 = v23 * 0x78;
    v15 = (long *)(v22 + 0x10);
    v11 = v13;
    do {
      if ((*v15 == 0xf) && (*(long *)v15[-1] == 0x75735f6e77617073 && *(long *)(v15[-1] + 7) == 0x6461657268746275)) {
        v16 = (char (*)[16])(v22 + 0x18);
        do {
          if ((*(long *)&v16[-1][8] == 0xd) && (**(long **)v16[-1] == 0x745f657461657263 && *(long *)((long)*(long **)v16[-1] + 5) == 0x6461657268745f65)) {
            __RINvMs3_NtCshxvaOLs88l5_5alloc3stre7replaceReECs9gzNNEMJy83_12delta_runner(&v8,*(unsigned long *)&(*v16)[8],*(unsigned long *)v16[1],"should report back herebelongs under this threadread_filedelta_threadskilllist_directorydelta_settingsmerge_worktreesedit_fileapply_patchfetchweb_searchsend_agent_messageline numbers are 1-basedlines",0x17,"belongs under this threadread_filedelta_threadskilllist_directorydelta_settingsmerge_worktreesedit_fileapply_patchfetchweb_searchsend_agent_messageline numbers are 1-basedlines",0x19);
            if (*(long *)*v16)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&(*v16)[8],*(long *)*v16,1);
            *(unsigned long *)&v4[8] = (unsigned long)v17;
            *(unsigned long *)v4 = (unsigned long)v8;
            *v16 = *(unsigned __int128 *)v4;
            *(int **)v16[1] = v18;
          }
          v16 = (char (*)[16])&v16[7][8];
          v13 -= 0x78;
        } while (v13);
        break;
      }
      v15 = &v15[0xf];
      v11 -= 0x78;
    } while (v11);
  }
  *(unsigned long *)&v5[8] = v22;
  *(unsigned long *)v5 = v10;
  *a0 = *(unsigned __int128 *)v5;
  *(long *)a0[1] = v23;
  if (!v9)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,v9 << 4,8);
  return;
label_102287b2c:
  v12 += 1;
  v16 = v14;
  if (v21 == v12) goto label_102287ec0;
  goto label_102287b3c;
label_102287d08:
  if (v12 == v9)
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecReE8grow_oneCsvumYCqu5Ni_7similar(&v9);
  *(char **)v20[v12] = "list_subagent_modelscreate_threadshould report back herebelongs under this threadread_filedelta_threadskilllist_directorydelta_settingsmerge_worktreesedit_fileapply_patchfetchweb_searchsend_agent_messageline numbers are 1-basedlines";
  *(unsigned long *)&v20[v12][8] = 0x14;
  v21 = v12 + 1;
  goto label_102287d50;
}
