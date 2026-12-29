// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: worktree_mount::worktree_storage::initialize_worktree_storage
// Address: 0x102f749b8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

long * __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage27initialize_worktree_storage(unsigned long a0,unsigned long a1)
{
  char v1 [16]; // q1 | stack - 0x128 | stack - 0x12f | stack - 0x130 | stack - 0x1af | stack - 0x1b0 | stack - 0x1b7 | stack - 0x1b8
  char v2 [16]; // q1 | stack - 0x128 | stack - 0x12f | stack - 0x130 | stack - 0x1af | stack - 0x1b0 | stack - 0x1b7 | stack - 0x1b8
  long *v3; // stack - 0x1c8 | x22
  long v4; // stack - 0xa7 | x10
  char v5 [16]; // q0 | stack - 0x124 | stack - 0x128 | stack - 0x138 | stack - 0x1b8 | stack - 0x1f0 | stack - 0xb0 | x1:x0 | x9
  char v6 [8]; // q0 | stack - 0x128 | stack - 0x250 | x9
  long v7; // stack - 0x9f | x9
  char v8 [16]; // q1 | stack - 0x128 | stack - 0x94
  char v9 [12]; // tmp
  unsigned int v10; // stack - 0x1c4 | w22
  unsigned char v11; // stack - 0x138 | w8
  undefined7 v12; // stack - 0x137 | stack - 0xa7
  char v13; // stack - 0x128 | stack - 0x98
  unsigned int v14; // stack - 0x124 | stack - 0x94 | w11
  unsigned char v15; // stack - 0x140 | stack - 0x188 | w8
  int v16; // stack - 0x1c8 | w8
  long v17; // d0 | stack - 0x220 | stack - 0x260 | w8 | x8
  char v18; // stack - 0x1f0 | w8
  char v19 [16]; // q0 | stack - 0x230 | stack - 0x270
  char v20 [16]; // q0 | stack - 0x230 | stack - 0x90 | x0 | x1 | x24 | x28
  char v21 [16]; // q0 | stack - 0x1c0 | stack - 0x1e8 | stack - 0x1f8 | stack - 0x208 | stack - 0x210 | x19 | x22 | x23 | x26 | x28 | x8
  char v22; // stack - 0x128 | stack - 0x1b0
  long *v23; // stack - 0xb0 | x22 | x24 | x28
  char v24 [16]; // q0 | stack - 0x1ec | stack - 0x230 | stack - 0x270 | stack - 0x90
  long *v25; // stack - 0x124 | stack - 0x248 | w9 | x8
  unsigned char v26; // stack - 0x100 | stack - 0x140 | stack - 0x188
  char v27; // stack - 0x150 | stack - 0xc8
  char v28; // stack - 0x120 | stack - 0x1a8
  bool v29; // tmpzr | zr
  long *v30; // x0 | x19 | x24
  long *v31; // stack - 0x140 | stack - 0x1c8 | stack - 0x1f8 | stack - 0x228 | stack - 0x230 | stack - 0x258 | stack - 0x288 | stack - 0xb0 | x0 | x1 | x10 | x19 | x22 | x23 | x24 | x26 | x27 | x8
  long *v32; // stack - 0x1c0 | stack - 0x1e8 | stack - 0x208 | stack - 0x210 | stack - 0x218 | stack - 0x278 | stack - 0x288 | x0 | x10 | x19 | x22 | x23 | x26 | x28 | x8 | x9
  long *v33; // stack - 0x1e8 | stack - 0xb0 | x0 | x23 | x24 | x28
  long v34; // d0 | stack - 0x140 | stack - 0x1f0 | stack - 0x250 | stack - 0x90 | x1 | x27 | x28 | x8 | x9
  void *v35; // pc | stack - 0x278 | x22 | x27 | x9
  long v36; // x0 | x20 | x9
  unsigned long v37; // stack - 0x138 | x11
  long v38; // stack - 0x128 | stack - 0x280 | x19 | x25 | x9
  long *v39; // stack - 0x1f8 | stack - 0x208 | stack - 0x218 | stack - 0x228 | stack - 0x278 | stack - 0x288 | x10 | x22 | x23 | x26 | x27 | x28 | x8 | x9
  char (*v40)[16]; // x25
  unsigned long v41; // d1 | stack - 0xa0
  long *v42; // q0 | stack - 0x228 | stack - 0x230 | stack - 0x258 | x19 | x24
  unsigned long v43; // stack - 0x240 | x9
  long v44; // stack - 0x220 | stack - 0x260 | x8
  long *v45; // stack - 0x218 | stack - 0x278 | stack - 0x288 | x10 | x22 | x23 | x9
  long v46; // d1 | stack - 0x1c8 | stack - 0x200 | x8
  long *v47; // q1 | stack - 0x1d0 | stack - 0x1f8 | x22 | x26
  char v48; // stack - 0x1ef
  unsigned short v49; // stack - 0x1ee
  unsigned int v50; // stack - 0x1ec
  long *v51; // stack - 0x1e8 | x23
  unsigned int v52; // stack - 0x1e0
  unsigned int v53; // stack - 0x1dc
  unsigned int v54; // stack - 0x1d8
  unsigned int v55; // stack - 0x1d4 | stack - 0x244 | w9
  long *v56; // q1 | stack - 0x1d0 | stack - 0x1f8
  unsigned int v57; // stack - 0x1c4 | w22
  unsigned char v58; // stack - 0x138 | stack - 0x1c0 | w11 | w8
  undefined7 v59; // stack - 0x137 | stack - 0x1bf
  unsigned char v60; // stack - 0x130 | stack - 0x1b8
  undefined7 v61; // stack - 0x12f | stack - 0x1b7
  undefined7 v62; // stack - 0x1af
  undefined7 v63; // stack - 0x11f | stack - 0x1a7
  char v64; // stack - 0x118 | stack - 0x1a0
  undefined7 v65; // stack - 0x117 | stack - 0x19f
  char v66; // stack - 0x110 | stack - 0x198
  undefined7 v67; // stack - 0x10f | stack - 0x197
  char v68; // stack - 0x108 | stack - 0x190
  undefined7 v69; // stack - 0x107 | stack - 0x18f
  undefined7 v70; // stack - 0x187 | stack - 0xff
  unsigned char v71; // stack - 0x138 | stack - 0x180 | stack - 0xf8
  undefined7 v72; // stack - 0x137 | stack - 0x17f | stack - 0xf7
  char v73; // stack - 0x178 | stack - 0xf0
  undefined7 v74; // stack - 0x177 | stack - 0xef
  char v75; // stack - 0x170 | stack - 0xe8
  undefined7 v76; // stack - 0x16f | stack - 0xe7
  char v77; // stack - 0x168 | stack - 0xe0
  undefined7 v78; // stack - 0x167 | stack - 0xdf
  char v79; // stack - 0x160 | stack - 0xd8
  undefined7 v80; // stack - 0x15f | stack - 0xd7
  char v81; // stack - 0x158 | stack - 0xd0
  undefined7 v82; // stack - 0x157 | stack - 0xcf
  undefined7 v83; // stack - 0x14f | stack - 0xc7
  unsigned long v84; // q0 | stack - 0x148 | stack - 0xc0
  unsigned char v85; // stack - 0x13f | w8
  undefined6 v86; // stack - 0x13e
  unsigned char v87; // stack - 0x138 | stack - 0x180 | stack - 0x1c0 | w11 | w8
  undefined7 v88; // stack - 0x137 | stack - 0x17f | stack - 0x1bf | stack - 0xa7
  unsigned char v89; // stack - 0x130 | stack - 0x1b8 | stack - 0xa0 | stack - 0xa8
  undefined7 v90; // stack - 0x12f | stack - 0x1b7 | stack - 0x9f | stack - 0xa7
  unsigned int v91; // stack - 0x128 | stack - 0x98
  unsigned int v92; // stack - 0x124 | stack - 0x94 | w11
  char v93; // stack - 0x120 | stack - 0x1a8 | stack - 0x1b0
  undefined7 v94; // stack - 0x11f | stack - 0x1a7 | stack - 0x1af
  char v95; // stack - 0x118 | stack - 0x1a0
  undefined7 v96; // stack - 0x117 | stack - 0x19f
  char v97; // stack - 0x110 | stack - 0x198
  undefined7 v98; // stack - 0x10f | stack - 0x197
  char v99; // stack - 0x108 | stack - 0x190
  undefined7 v100; // stack - 0x107 | stack - 0x18f
  unsigned char v101; // stack - 0x100 | stack - 0x188
  undefined7 v102; // stack - 0x187 | stack - 0xff
  unsigned char v103; // stack - 0x180 | stack - 0xf8
  undefined7 v104; // stack - 0x17f | stack - 0xf7
  char v105; // stack - 0x178 | stack - 0xf0
  undefined7 v106; // stack - 0x177 | stack - 0xef
  char v107; // stack - 0x170 | stack - 0xe8
  undefined7 v108; // stack - 0x16f | stack - 0xe7
  char v109; // stack - 0x168 | stack - 0xe0
  undefined7 v110; // stack - 0x167 | stack - 0xdf
  char v111; // stack - 0x160 | stack - 0xd8
  undefined7 v112; // stack - 0x15f | stack - 0xd7
  char v113; // stack - 0x158 | stack - 0xd0
  undefined7 v114; // stack - 0x157 | stack - 0xcf
  char v115; // stack - 0xc8
  undefined7 v116; // stack - 0xc7
  unsigned long v117; // q0 | stack - 0xc0
  unsigned char v118; // stack - 0x130 | stack - 0x138 | stack - 0xa8 | w8
  undefined7 v119; // stack - 0x12f | stack - 0x137 | stack - 0xa7
  unsigned char v120; // stack - 0x130 | stack - 0xa0
  undefined7 v121; // stack - 0x12f | stack - 0x9f
  unsigned int v122; // stack - 0x128 | stack - 0x98
  unsigned int v123; // stack - 0x124 | stack - 0x94 | w11
  unsigned long v124; // stack - 0x80
  
  __RNvMsf_NtCs3D23YHuNlAj_7deltadb7storageNtB5_18StorageTransaction3sql(&v15);
  v36 = CONCAT62(v86,CONCAT11(v85,v15));
  if (!v36)
    return (long *)CONCAT71(v88,v87);
  __RNvNtNtCs3D23YHuNlAj_7deltadb7storage8app_meta12read_version(&v16,v36,(long *)CONCAT71(v88,v87),"worktree_mount_schema_versionSELECT history_id, repository_id, cloud_worktree_id FROM app_worktree_historiesSELECT history_id, timeline_id, last_used_at, state FROM app_retained_worktrees\n             ORDER BY history_id, timeline_idDROP TABLE app_retained_worktreesDROP TABLE app_worktree_historiesSELECT history_id, timeline_id, cloud_worktree_id, state FROM app_shared_worktrees ORDER BY history_id, timeline_idDROP TABLE app_shared_worktreeslegacy registry key does not match its stublast_used_atretained worktree key does not match its stublegacy worktree registry reappeared after migration; update Delta before continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa Display implementation returned an error unexpectedlyErrorKeyleaf_decordotted_decor",0x1d);
  if (v16 == 1)
    return (long *)CONCAT71(v59,v58);
  v10 = v57;
  v30 = (long *)__RNvCs22YO9kUvf1T_14worktree_mount23initialize_mount_tables(a0);
  if (v30)
    return v30;
  __RNvMsf_NtCs3D23YHuNlAj_7deltadb7storageNtB5_18StorageTransaction7sql_mut(&v15,a0);
  v36 = CONCAT62(v86,CONCAT11(v85,v15));
  v30 = (long *)CONCAT71(v88,v87);
  if (!v36)
    return v30;
  v31 = (long *)__RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage22ensure_identity_tables(v36,v30);
  if (v31)
    return v31;
  if (3 <= v10) { // branch-flip
    v38 = v30[7];
    __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage12table_exists(&v15,v36,*(unsigned long *)(v38 + 0x18),"app_shared_worktreesapp_retained_worktreesapp_worktree_historiesapp_worktreesSELECT history_id, state, last_used_at, repository_id, cloud_worktree_id\n             FROM app_worktrees WHERE state IS NOT NULL ORDER BY history_idworktree residency requires migration; open the database for writing with this version of DeltaSELECT cloud_worktree_id FROM app_worktrees WHERE history_id = ?worktree history is not retained or mountedcloud_worktree_idUPDATE app_worktrees SET cloud_worktree_id = ? WHERE history_id = ?worktree history already has another Cloud identitySELECT history_id FROM app_worktrees WHERE history_id = ? AND state IS NOT NULLCREATE TABLE IF NOT EXISTS app_worktrees (\n            history_id BLOB PRIMARY KEY NOT NULL,\n            repository_id BLOB NOT NULL,\n            cloud_worktree_id TEXT UNIQUE,\n            last_used_at INTEGER,\n            state BLOB,\n            CHECK ((last_used_at IS NULL) = (state IS NULL))\n        )history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE app_worktrees SET state = NULL, last_used_at = NULL\n         WHERE history_id = ? AND last_used_at = ? AND state = ?worktree_mount_schema_versionSELECT history_id, repository_id, cloud_worktree_id FROM app_worktree_historiesSELECT history_id, timeline_id, last_used_at, state FROM app_retained_worktrees\n             ORDER BY history_id, timeline_idDROP TABLE app_retained_worktreesDROP TABLE app_worktree_historiesSELECT history_id, timeline_id, cloud_worktree_id, state FROM app_shared_worktrees ORDER BY history_id, timeline_idDROP TABLE app_shared_worktreeslegacy registry key does not match its stublast_used_atretained worktree key does not match its stublegacy worktree registry reappeared after migration; update Delta before continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa Display implementation returned an error unexpectedlyErrorKeyleaf_decordotted_decor",0x14);
    if (!(v15 & 1)) {
      if (!(v85 & 1)) {
        __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage12table_exists(&v15,v36,*(unsigned long *)(v38 + 0x18),"app_worktree_historiesapp_worktreesSELECT history_id, state, last_used_at, repository_id, cloud_worktree_id\n             FROM app_worktrees WHERE state IS NOT NULL ORDER BY history_idworktree residency requires migration; open the database for writing with this version of DeltaSELECT cloud_worktree_id FROM app_worktrees WHERE history_id = ?worktree history is not retained or mountedcloud_worktree_idUPDATE app_worktrees SET cloud_worktree_id = ? WHERE history_id = ?worktree history already has another Cloud identitySELECT history_id FROM app_worktrees WHERE history_id = ? AND state IS NOT NULLCREATE TABLE IF NOT EXISTS app_worktrees (\n            history_id BLOB PRIMARY KEY NOT NULL,\n            repository_id BLOB NOT NULL,\n            cloud_worktree_id TEXT UNIQUE,\n            last_used_at INTEGER,\n            state BLOB,\n            CHECK ((last_used_at IS NULL) = (state IS NULL))\n        )history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE app_worktrees SET state = NULL, last_used_at = NULL\n         WHERE history_id = ? AND last_used_at = ? AND state = ?worktree_mount_schema_versionSELECT history_id, repository_id, cloud_worktree_id FROM app_worktree_historiesSELECT history_id, timeline_id, last_used_at, state FROM app_retained_worktrees\n             ORDER BY history_id, timeline_idDROP TABLE app_retained_worktreesDROP TABLE app_worktree_historiesSELECT history_id, timeline_id, cloud_worktree_id, state FROM app_shared_worktrees ORDER BY history_id, timeline_idDROP TABLE app_shared_worktreeslegacy registry key does not match its stublast_used_atretained worktree key does not match its stublegacy worktree registry reappeared after migration; update Delta before continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa Display implementation returned an error unexpectedlyErrorKeyleaf_decordotted_decor",0x16);
        if (v15 == 1) {
          return (long *)CONCAT71(v88,v87);
        }
        if (!(v85 & 1)) {
          __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage12table_exists(&v15,v36,*(unsigned long *)(v38 + 0x18),"app_retained_worktreesapp_worktree_historiesapp_worktreesSELECT history_id, state, last_used_at, repository_id, cloud_worktree_id\n             FROM app_worktrees WHERE state IS NOT NULL ORDER BY history_idworktree residency requires migration; open the database for writing with this version of DeltaSELECT cloud_worktree_id FROM app_worktrees WHERE history_id = ?worktree history is not retained or mountedcloud_worktree_idUPDATE app_worktrees SET cloud_worktree_id = ? WHERE history_id = ?worktree history already has another Cloud identitySELECT history_id FROM app_worktrees WHERE history_id = ? AND state IS NOT NULLCREATE TABLE IF NOT EXISTS app_worktrees (\n            history_id BLOB PRIMARY KEY NOT NULL,\n            repository_id BLOB NOT NULL,\n            cloud_worktree_id TEXT UNIQUE,\n            last_used_at INTEGER,\n            state BLOB,\n            CHECK ((last_used_at IS NULL) = (state IS NULL))\n        )history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE app_worktrees SET state = NULL, last_used_at = NULL\n         WHERE history_id = ? AND last_used_at = ? AND state = ?worktree_mount_schema_versionSELECT history_id, repository_id, cloud_worktree_id FROM app_worktree_historiesSELECT history_id, timeline_id, last_used_at, state FROM app_retained_worktrees\n             ORDER BY history_id, timeline_idDROP TABLE app_retained_worktreesDROP TABLE app_worktree_historiesSELECT history_id, timeline_id, cloud_worktree_id, state FROM app_shared_worktrees ORDER BY history_id, timeline_idDROP TABLE app_shared_worktreeslegacy registry key does not match its stublast_used_atretained worktree key does not match its stublegacy worktree registry reappeared after migration; update Delta before continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa Display implementation returned an error unexpectedlyErrorKeyleaf_decordotted_decor",0x16);
          if (v15 == 1) {
            return (long *)CONCAT71(v88,v87);
          }
          if (v85 != 1)
            return NULL;
        }
      }
      return (long *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs22YO9kUvf1T_14worktree_mount("legacy worktree registry reappeared after migration; update Delta before continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa Display implementation returned an error unexpectedlyErrorKeyleaf_decordotted_decor",0x53); // tail-call
    }
  }
  else {
    v38 = v30[7];
    __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage12table_exists(&v15,v36,*(unsigned long *)(v38 + 0x18),"app_worktree_historiesapp_worktreesSELECT history_id, state, last_used_at, repository_id, cloud_worktree_id\n             FROM app_worktrees WHERE state IS NOT NULL ORDER BY history_idworktree residency requires migration; open the database for writing with this version of DeltaSELECT cloud_worktree_id FROM app_worktrees WHERE history_id = ?worktree history is not retained or mountedcloud_worktree_idUPDATE app_worktrees SET cloud_worktree_id = ? WHERE history_id = ?worktree history already has another Cloud identitySELECT history_id FROM app_worktrees WHERE history_id = ? AND state IS NOT NULLCREATE TABLE IF NOT EXISTS app_worktrees (\n            history_id BLOB PRIMARY KEY NOT NULL,\n            repository_id BLOB NOT NULL,\n            cloud_worktree_id TEXT UNIQUE,\n            last_used_at INTEGER,\n            state BLOB,\n            CHECK ((last_used_at IS NULL) = (state IS NULL))\n        )history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE app_worktrees SET state = NULL, last_used_at = NULL\n         WHERE history_id = ? AND last_used_at = ? AND state = ?worktree_mount_schema_versionSELECT history_id, repository_id, cloud_worktree_id FROM app_worktree_historiesSELECT history_id, timeline_id, last_used_at, state FROM app_retained_worktrees\n             ORDER BY history_id, timeline_idDROP TABLE app_retained_worktreesDROP TABLE app_worktree_historiesSELECT history_id, timeline_id, cloud_worktree_id, state FROM app_shared_worktrees ORDER BY history_id, timeline_idDROP TABLE app_shared_worktreeslegacy registry key does not match its stublast_used_atretained worktree key does not match its stublegacy worktree registry reappeared after migration; update Delta before continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa Display implementation returned an error unexpectedlyErrorKeyleaf_decordotted_decor",0x16);
    if (!(v15 & 1)) {
      if (v85 == 1) {
        (*(void *)v30[4])(&v15,v36,"SELECT history_id, repository_id, cloud_worktree_id FROM app_worktree_historiesSELECT history_id, timeline_id, last_used_at, state FROM app_retained_worktrees\n             ORDER BY history_id, timeline_idDROP TABLE app_retained_worktreesDROP TABLE app_worktree_historiesSELECT history_id, timeline_id, cloud_worktree_id, state FROM app_shared_worktrees ORDER BY history_id, timeline_idDROP TABLE app_shared_worktreeslegacy registry key does not match its stublast_used_atretained worktree key does not match its stublegacy worktree registry reappeared after migration; update Delta before continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa Display implementation returned an error unexpectedlyErrorKeyleaf_decordotted_decor",0x4f,8,0);
        v46 = CONCAT62(v86,CONCAT11(v85,v15));
        *(long **)&v21[8] = (long *)CONCAT71(v88,v87);
        if (v46 == -1)
          return *(long **)&v21[8];
        v34 = CONCAT71(v90,v89);
        *(unsigned int *)&v5[8] = v91;
        *(unsigned long *)v5 = v34;
        *(unsigned int *)&v5[0xc] = v92;
        v62 = SUB167(*(unsigned __int128 *)v5,9);
        v22 = (char)v91;
        v61 = v90;
        v60 = v89;
        v63 = v94;
        v28 = v93;
        v57 = (unsigned int)((undefined6)v86 >> 0x10);
        v16 = v46;
        v59 = v88;
        v58 = v87;
        v31 = &(*(long **)&v21[8])[v34 * 5];
        *(unsigned long *)v21 = (unsigned long)*(long **)&v21[8];
        v47 = v31;
        if (v34) {
          v40 = (char (*)[16])((unsigned long)&v17 | 4);
          v32 = *(long **)&v21[8];
          do {
            v39 = &v32[5];
            v34 = *v32;
            *(unsigned __int128 *)v5 = *(char (*)[16])&v32[1];
            v41 = *(unsigned long *)*(char (*)[12])&v32[3];
            v9 = *(char (*)[12])&v32[3];
            v119 = SUB167(*(unsigned __int128 *)v5,9);
            v118 = SUB161(*(unsigned __int128 *)v5,8);
            v23 = SUB168(*(unsigned __int128 *)v5,0);
            v121 = (undefined7)((unsigned long)v41 >> 8);
            v120 = v41;
            v123 = (unsigned int)((unsigned long)v32[4] >> 0x20);
            v122 = (unsigned int)v32[4];
            if (v34 == -1) goto label_102f74da0;
            v86 = (undefined6)((unsigned long)v34 >> 0x10);
            v85 = (unsigned long)v34 >> 8;
            v15 = v34;
            *(unsigned int *)&v8[0xc] = v123;
            memcpy(&v8,&v9,0xc);
            v88 = SUB167(*(unsigned __int128 *)v5,1);
            v87 = SUB161(*(unsigned __int128 *)v5,0);
            v94 = SUB167(*(unsigned __int128 *)v8,9);
            v93 = SUB121(v9,8);
            v92 = SUB124(v9,4);
            v91 = SUB124(v9,0);
            v89 = v118;
            v90 = v119;
            __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(&v18,&v15,"history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE app_worktrees SET state = NULL, last_used_at = NULL\n         WHERE history_id = ? AND last_used_at = ? AND state = ?worktree_mount_schema_versionSELECT history_id, repository_id, cloud_worktree_id FROM app_worktree_historiesSELECT history_id, timeline_id, last_used_at, state FROM app_retained_worktrees\n             ORDER BY history_id, timeline_idDROP TABLE app_retained_worktreesDROP TABLE app_worktree_historiesSELECT history_id, timeline_id, cloud_worktree_id, state FROM app_shared_worktrees ORDER BY history_id, timeline_idDROP TABLE app_shared_worktreeslegacy registry key does not match its stublast_used_atretained worktree key does not match its stublegacy worktree registry reappeared after migration; update Delta before continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa Display implementation returned an error unexpectedlyErrorKeyleaf_decordotted_decor",10);
            v33 = v51;
            v34 = CONCAT44(v50,CONCAT22(v49,CONCAT11(v48,v18)));
            v32 = v51;
            if (v34 == -1) goto label_102f74d60;
            __RNvMNtCsghpBqRFaYSg_4uuid7builderNtB4_4Uuid10from_slice(&v17,v51,CONCAT44(v53,v52));
            if ((int)v17 != -1) {
label_102f75790:
              *(unsigned long *)&v21[8] = v39;
              *(unsigned __int128 *)v24 = *v40;
              v54 = SUB164(*(unsigned __int128 *)v6,8);
              v53 = SUB164(*(unsigned __int128 *)v6,4);
              v52 = SUB164(*(unsigned __int128 *)v24,0xc);
              v51 = SUB168(*(unsigned __int128 *)v24,4);
              v50 = SUB164(*(unsigned __int128 *)v24,0);
              v55 = ((unsigned int *)&v25)[1];
              v49 = (unsigned short)((unsigned long)v17 >> 0x10);
              v48 = (char)((unsigned long)v17 >> 8);
              v18 = v17;
              v32 = (long *)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCsghpBqRFaYSg_4uuid5error5ErrorE4fromCs22YO9kUvf1T_14worktree_mount(&v18);
label_102f757dc:
              if (v34)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1);
              goto label_102f74d64;
            }
            *(unsigned __int128 *)v19 = *v40;
            memcpy(&v24,&v19,0x10);
            if (v34)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1);
            __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(&v18,&v15,(char *)0x107e6ba9c,0xd);
            v33 = v51;
            v34 = CONCAT44(v50,CONCAT22(v49,CONCAT11(v48,v18)));
            v32 = v51;
            if (v34 == -1) goto label_102f74d60;
            __RNvMNtCsghpBqRFaYSg_4uuid7builderNtB4_4Uuid10from_slice(&v17,v51,CONCAT44(v53,v52));
            if ((int)v17 != -1) goto label_102f75790;
            *(unsigned __int128 *)v24 = *v40;
            memcpy(&v20,&v24,0x10);
            if (v34)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1);
            v32 = (long *)__RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage15ensure_identity(v36,v30,v19,v20);
            if (v32) {
label_102f74d60:
              *(unsigned long *)&v21[8] = v39;
label_102f74d64:
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowECs22YO9kUvf1T_14worktree_mount(&v15);
              __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(v21);
              v36 = *(long *)CONCAT71(v62,v22) + -1;
              *(long *)CONCAT71(v62,v22) = v36;
              if (!v36) {
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v22);
                return v32;
              }
              return v32;
            }
            __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs22YO9kUvf1T_14worktree_mount(&v18,&v15,"cloud_worktree_idUPDATE app_worktrees SET cloud_worktree_id = ? WHERE history_id = ?worktree history already has another Cloud identitySELECT history_id FROM app_worktrees WHERE history_id = ? AND state IS NOT NULLCREATE TABLE IF NOT EXISTS app_worktrees (\n            history_id BLOB PRIMARY KEY NOT NULL,\n            repository_id BLOB NOT NULL,\n            cloud_worktree_id TEXT UNIQUE,\n            last_used_at INTEGER,\n            state BLOB,\n            CHECK ((last_used_at IS NULL) = (state IS NULL))\n        )history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE app_worktrees SET state = NULL, last_used_at = NULL\n         WHERE history_id = ? AND last_used_at = ? AND state = ?worktree_mount_schema_versionSELECT history_id, repository_id, cloud_worktree_id FROM app_worktree_historiesSELECT history_id, timeline_id, last_used_at, state FROM app_retained_worktrees\n             ORDER BY history_id, timeline_idDROP TABLE app_retained_worktreesDROP TABLE app_worktree_historiesSELECT history_id, timeline_id, cloud_worktree_id, state FROM app_shared_worktrees ORDER BY history_id, timeline_idDROP TABLE app_shared_worktreeslegacy registry key does not match its stublast_used_atretained worktree key does not match its stublegacy worktree registry reappeared after migration; update Delta before continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa Display implementation returned an error unexpectedlyErrorKeyleaf_decordotted_decor",0x11);
            v33 = v51;
            v34 = CONCAT44(v50,CONCAT22(v49,CONCAT11(v48,v18)));
            v32 = v51;
            if (v34 == -2) goto label_102f74d60;
            if (v34 != -1) {
              __RNvXs12_Csakq3HPjOKnm_10entity_idsNtB6_20OrganizationInviteIdNtNtNtCs8Mbv00yxnRz_4core3str6traits7FromStr8from_str(&v18,v51,CONCAT44(v53,v52));
              if (v18 != '\x01') { // branch-flip
                v32 = (long *)__RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage18set_cloud_identity(v36,v30,v19,CONCAT44(v53,v52),CONCAT44(v55,v54));
                if (!v32) {
                  if (v34)
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1);
                  goto label_102f74bc8;
                }
                *(unsigned long *)&v21[8] = v39;
              }
              else {
                *(unsigned long *)&v21[8] = v39;
                v32 = (long *)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshzAZL2CbgnI_4ulid6base3211DecodeErrorE4fromCs22YO9kUvf1T_14worktree_mount((unsigned char)v48);
              }
              goto label_102f757dc;
            }
label_102f74bc8:
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowECs22YO9kUvf1T_14worktree_mount(&v15);
            v32 = v39;
          } while (v39 != v31);
          v39 = v31;
label_102f74da0:
          *(unsigned long *)&v21[8] = v39;
        }
        __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(v21);
        v34 = *(long *)CONCAT71(v62,v22) + -1;
        *(long *)CONCAT71(v62,v22) = v34;
        if (!v34)
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v22);
      }
      __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage12table_exists(&v15,v36,*(unsigned long *)(v38 + 0x18),"app_retained_worktreesapp_worktree_historiesapp_worktreesSELECT history_id, state, last_used_at, repository_id, cloud_worktree_id\n             FROM app_worktrees WHERE state IS NOT NULL ORDER BY history_idworktree residency requires migration; open the database for writing with this version of DeltaSELECT cloud_worktree_id FROM app_worktrees WHERE history_id = ?worktree history is not retained or mountedcloud_worktree_idUPDATE app_worktrees SET cloud_worktree_id = ? WHERE history_id = ?worktree history already has another Cloud identitySELECT history_id FROM app_worktrees WHERE history_id = ? AND state IS NOT NULLCREATE TABLE IF NOT EXISTS app_worktrees (\n            history_id BLOB PRIMARY KEY NOT NULL,\n            repository_id BLOB NOT NULL,\n            cloud_worktree_id TEXT UNIQUE,\n            last_used_at INTEGER,\n            state BLOB,\n            CHECK ((last_used_at IS NULL) = (state IS NULL))\n        )history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE app_worktrees SET state = NULL, last_used_at = NULL\n         WHERE history_id = ? AND last_used_at = ? AND state = ?worktree_mount_schema_versionSELECT history_id, repository_id, cloud_worktree_id FROM app_worktree_historiesSELECT history_id, timeline_id, last_used_at, state FROM app_retained_worktrees\n             ORDER BY history_id, timeline_idDROP TABLE app_retained_worktreesDROP TABLE app_worktree_historiesSELECT history_id, timeline_id, cloud_worktree_id, state FROM app_shared_worktrees ORDER BY history_id, timeline_idDROP TABLE app_shared_worktreeslegacy registry key does not match its stublast_used_atretained worktree key does not match its stublegacy worktree registry reappeared after migration; update Delta before continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa Display implementation returned an error unexpectedlyErrorKeyleaf_decordotted_decor",0x16);
      if (!(v15 & 1)) {
        if (v85 == 1) {
          v35 = (void *)v30[4];
          (*v35)(&v15,v36,"SELECT history_id, timeline_id, last_used_at, state FROM app_retained_worktrees\n             ORDER BY history_id, timeline_idDROP TABLE app_retained_worktreesDROP TABLE app_worktree_historiesSELECT history_id, timeline_id, cloud_worktree_id, state FROM app_shared_worktrees ORDER BY history_id, timeline_idDROP TABLE app_shared_worktreeslegacy registry key does not match its stublast_used_atretained worktree key does not match its stublegacy worktree registry reappeared after migration; update Delta before continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa Display implementation returned an error unexpectedlyErrorKeyleaf_decordotted_decor",0x7d,8,0);
          v17 = CONCAT62(v86,CONCAT11(v85,v15));
          v31 = (long *)CONCAT71(v88,v87);
          if (v17 == -1)
            return v31;
          v34 = CONCAT71(v90,v89);
          *(unsigned int *)&v6[8] = v91;
          *(unsigned long *)v6 = v34;
          ((unsigned int *)&v25)[1] = v92;
          v43 = CONCAT71(v94,v93);
          v32 = &v31[v34 * 5];
          *(unsigned long *)&v24[8] = (unsigned long)v31;
          *(unsigned long *)v24 = (unsigned long)v31;
          v42 = v31;
          v44 = v17;
          v45 = v32;
          if (v34) {
            do {
              v39 = &v31[5];
              v34 = *v31;
              *(unsigned __int128 *)v21 = *(char (*)[16])&v31[1];
              v46 = v31[3];
              v47 = (long *)v31[4];
              if (v34 == -1) goto label_102f7512c;
              v50 = (unsigned int)((unsigned long)v34 >> 0x20);
              v49 = (unsigned short)((unsigned long)v34 >> 0x10);
              v48 = (char)((unsigned long)v34 >> 8);
              v18 = v34;
              v53 = SUB164(*(unsigned __int128 *)v21,0xc);
              v52 = SUB164(*(unsigned __int128 *)v21,8);
              v51 = SUB168(*(unsigned __int128 *)v21,0);
              v55 = (unsigned int)((unsigned long)v46 >> 0x20);
              v54 = (unsigned int)v46;
              v56 = v47;
              __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(&v23,&v18,(char *)0x107e6bb43,5);
              v33 = v23;
              v31 = (long *)CONCAT71(v119,v118);
              if (v23 == (long *)0xffffffffffffffff) {
label_102f75788:
                *(unsigned long *)&v24[8] = (unsigned long)v39;
                goto label_102f7585c;
              }
              __RNvYNtNtCs22YO9kUvf1T_14worktree_mount16worktree_storage22StoredRetainedWorktreeNtCscrEF41KkH36_9versioned9Versioned21deserialize_versionedB6_(&v15,v31,CONCAT71(v121,v120));
              v3 = (long *)CONCAT62(v86,CONCAT11(v85,v15));
              if (v87 == 2) {
                *(unsigned long *)&v24[8] = (unsigned long)v39;
                v30 = v31;
                goto label_102f75714;
              }
              v26 = v101;
              v69 = v100;
              v71 = v103;
              v70 = v102;
              v73 = v105;
              v72 = v104;
              v75 = v107;
              v74 = v106;
              v77 = v109;
              v76 = v108;
              v78 = v110;
              v80 = v112;
              v79 = v111;
              v82 = v114;
              v81 = v113;
              v60 = v89;
              v59 = v88;
              v22 = (char)v91;
              v61 = v90;
              v62 = CONCAT43(v92,SUB43(v91,1));
              v28 = v93;
              v64 = v95;
              v63 = v94;
              v68 = v99;
              v67 = v98;
              v66 = v97;
              v65 = v96;
              v57 = (unsigned int)((undefined6)v86 >> 0x10);
              v16 = (int)v3;
              v58 = v87;
              if (v33)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,v33,1);
              __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(&v15,&v18,"history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE app_worktrees SET state = NULL, last_used_at = NULL\n         WHERE history_id = ? AND last_used_at = ? AND state = ?worktree_mount_schema_versionSELECT history_id, repository_id, cloud_worktree_id FROM app_worktree_historiesSELECT history_id, timeline_id, last_used_at, state FROM app_retained_worktrees\n             ORDER BY history_id, timeline_idDROP TABLE app_retained_worktreesDROP TABLE app_worktree_historiesSELECT history_id, timeline_id, cloud_worktree_id, state FROM app_shared_worktrees ORDER BY history_id, timeline_idDROP TABLE app_shared_worktreeslegacy registry key does not match its stublast_used_atretained worktree key does not match its stublegacy worktree registry reappeared after migration; update Delta before continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa Display implementation returned an error unexpectedlyErrorKeyleaf_decordotted_decor",10);
              v34 = CONCAT62(v86,CONCAT11(v85,v15));
              v33 = (long *)CONCAT71(v88,v87);
              v31 = v33;
              if (v34 == -1) {
label_102f756dc:
                *(unsigned long *)&v24[8] = (unsigned long)v39;
                goto label_102f75854;
              }
              v88 = v72;
              v87 = v71;
              v86 = (undefined6)((undefined7)v70 >> 8);
              v85 = (unsigned char)v70;
              v15 = v26;
              if ((CONCAT71(v90,v89) != 0x10) || (*v33 != CONCAT62(v86,(short)CONCAT71(v70,v26)) || v33[1] != CONCAT71(v72,v71))) {
                *(unsigned long *)&v24[8] = (unsigned long)v39;
                if (v34)
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1); // crossjump-dupe
                goto label_102f758fc;
              }
              if (v34)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1);
              __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(v20,&v18,"timeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE app_worktrees SET state = NULL, last_used_at = NULL\n         WHERE history_id = ? AND last_used_at = ? AND state = ?worktree_mount_schema_versionSELECT history_id, repository_id, cloud_worktree_id FROM app_worktree_historiesSELECT history_id, timeline_id, last_used_at, state FROM app_retained_worktrees\n             ORDER BY history_id, timeline_idDROP TABLE app_retained_worktreesDROP TABLE app_worktree_historiesSELECT history_id, timeline_id, cloud_worktree_id, state FROM app_shared_worktrees ORDER BY history_id, timeline_idDROP TABLE app_shared_worktreeslegacy registry key does not match its stublast_used_atretained worktree key does not match its stublegacy worktree registry reappeared after migration; update Delta before continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa Display implementation returned an error unexpectedlyErrorKeyleaf_decordotted_decor",0xb);
              v34 = *(unsigned long *)v20;
              v33 = (long *)*(unsigned long *)&v20[8];
              v31 = (long *)*(unsigned long *)&v20[8];
              if (*(unsigned long *)v20 == -1) goto label_102f756dc;
              __RNvYNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtCscrEF41KkH36_9versioned9Versioned21deserialize_versionedCs22YO9kUvf1T_14worktree_mount(&v15,*(unsigned long *)&v20[8],v124);
              v12 = v88;
              v11 = v87;
              v31 = (long *)CONCAT62(v86,CONCAT11(v85,v15));
              if (v87 == 2) {
                *(unsigned long *)&v24[8] = (unsigned long)v39;
                if (v34)
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1);
                goto label_102f75854;
              }
              v14 = v92;
              v13 = (char)v91;
              v7 = CONCAT17((char)v91,v90);
              v4 = CONCAT17(v89,v88);
              v10 = (unsigned int)v91 >> 8;
              v123 = v92;
              v118 = v87;
              v122 = v91;
              v121 = v90;
              v120 = v89;
              v119 = v88;
              memcpy(&v1[1],&v61,7);
              v1[0] = v60;
              v1[8] = v22;
              memcpy(&v1[9],&v62,7);
              v88 = v59;
              v87 = v58;
              v86 = (undefined6)(CONCAT44(v57,v16) >> 0x10);
              v85 = (unsigned int)v16 >> 8;
              v15 = v16;
              v92 = (unsigned int)((undefined7)v62 >> 0x18);
              v91 = SUB164(*(unsigned __int128 *)v1,8);
              v23 = v31;
              if (((long *)CONCAT62(v86,(short)v16) != v31) || (v11 != v58)) {
                *(unsigned long *)&v24[8] = (unsigned long)v39;
                v89 = v60;
                v90 = v61;
                if (v34) {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1);
                }
label_102f758fc:
                v31 = (long *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs22YO9kUvf1T_14worktree_mount("retained worktree key does not match its stublegacy worktree registry reappeared after migration; update Delta before continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa Display implementation returned an error unexpectedlyErrorKeyleaf_decordotted_decor",0x2d);
                goto label_102f75854;
              }
              if (v11 & 1) // branch-flip
                v29 = v4 == CONCAT17(v60,v59) && v7 == CONCAT17(v22,v61);
              else {
                *(char *)&v123 = (char)v14;
                v29 = 0;
                if (CONCAT17(v89,v12) == CONCAT17(v60,v59) && CONCAT17(v13,v90) == CONCAT17(v22,v61))
                  v29 = CONCAT13((char)v123,(undefined3)v10) == (int)v62;
              }
              v89 = v60;
              v90 = v61;
              v123 = v14;
              if (v34)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1);
              if (!v29) {
                *(unsigned long *)&v24[8] = (unsigned long)v39;
                goto label_102f758fc;
              }
              v102 = v70;
              v101 = v26;
              v104 = v72;
              v103 = v71;
              v106 = v74;
              v105 = v73;
              v108 = v76;
              v107 = v75;
              v110 = v78;
              v109 = v77;
              v112 = v80;
              v111 = v79;
              v114 = v82;
              v113 = v81;
              v86 = (undefined6)(CONCAT44(v57,v16) >> 0x10);
              v85 = (unsigned int)v16 >> 8;
              v15 = v16;
              v88 = v59;
              v87 = v58;
              v90 = v61;
              v89 = v60;
              v92 = (unsigned int)((undefined7)v62 >> 0x18);
              v91 = (unsigned int)CONCAT71(v62,v22);
              v96 = v65;
              v95 = v64;
              v94 = v63;
              v93 = v28;
              v100 = v69;
              v99 = v68;
              v98 = v67;
              v97 = v66;
              *(unsigned __int128 *)v5 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxECs22YO9kUvf1T_14worktree_mount(&v18,"last_used_atretained worktree key does not match its stublegacy worktree registry reappeared after migration; update Delta before continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa Display implementation returned an error unexpectedlyErrorKeyleaf_decordotted_decor",0xc);
              v31 = SUB168(*(unsigned __int128 *)v5,8);
              if (SUB168(*(unsigned __int128 *)v5,0) & 1) goto label_102f756dc;
              v31 = (long *)__RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage17migrate_residency(v36,v35,v30[8],&v15,v31);
              if (v31) goto label_102f75788;
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowECs22YO9kUvf1T_14worktree_mount(&v18);
              v31 = v39;
            } while (v39 != v32);
            v39 = v32;
label_102f7512c:
            *(unsigned long *)&v24[8] = (unsigned long)v39;
          }
          __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(v24);
          v34 = *v25;
          *v25 = v34 + -1;
          if (!(v34 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v25);
          *(unsigned __int128 *)v5 = (*(void *)v30[8])(v36,"DROP TABLE app_retained_worktreesDROP TABLE app_worktree_historiesSELECT history_id, timeline_id, cloud_worktree_id, state FROM app_shared_worktrees ORDER BY history_id, timeline_idDROP TABLE app_shared_worktreeslegacy registry key does not match its stublast_used_atretained worktree key does not match its stublegacy worktree registry reappeared after migration; update Delta before continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa Display implementation returned an error unexpectedlyErrorKeyleaf_decordotted_decor",0x21,8,0);
          if (SUB168(*(unsigned __int128 *)v5,0) == 1)
            return SUB168(*(unsigned __int128 *)v5,8);
        }
        __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage12table_exists(&v15,v36,*(unsigned long *)(v38 + 0x18),"app_worktree_historiesapp_worktreesSELECT history_id, state, last_used_at, repository_id, cloud_worktree_id\n             FROM app_worktrees WHERE state IS NOT NULL ORDER BY history_idworktree residency requires migration; open the database for writing with this version of DeltaSELECT cloud_worktree_id FROM app_worktrees WHERE history_id = ?worktree history is not retained or mountedcloud_worktree_idUPDATE app_worktrees SET cloud_worktree_id = ? WHERE history_id = ?worktree history already has another Cloud identitySELECT history_id FROM app_worktrees WHERE history_id = ? AND state IS NOT NULLCREATE TABLE IF NOT EXISTS app_worktrees (\n            history_id BLOB PRIMARY KEY NOT NULL,\n            repository_id BLOB NOT NULL,\n            cloud_worktree_id TEXT UNIQUE,\n            last_used_at INTEGER,\n            state BLOB,\n            CHECK ((last_used_at IS NULL) = (state IS NULL))\n        )history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE app_worktrees SET state = NULL, last_used_at = NULL\n         WHERE history_id = ? AND last_used_at = ? AND state = ?worktree_mount_schema_versionSELECT history_id, repository_id, cloud_worktree_id FROM app_worktree_historiesSELECT history_id, timeline_id, last_used_at, state FROM app_retained_worktrees\n             ORDER BY history_id, timeline_idDROP TABLE app_retained_worktreesDROP TABLE app_worktree_historiesSELECT history_id, timeline_id, cloud_worktree_id, state FROM app_shared_worktrees ORDER BY history_id, timeline_idDROP TABLE app_shared_worktreeslegacy registry key does not match its stublast_used_atretained worktree key does not match its stublegacy worktree registry reappeared after migration; update Delta before continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa Display implementation returned an error unexpectedlyErrorKeyleaf_decordotted_decor",0x16);
        if (!(v15 & 1)) {
          if (v85 == 1) {
            *(unsigned __int128 *)v5 = (*(void *)v30[8])(v36,"DROP TABLE app_worktree_historiesSELECT history_id, timeline_id, cloud_worktree_id, state FROM app_shared_worktrees ORDER BY history_id, timeline_idDROP TABLE app_shared_worktreeslegacy registry key does not match its stublast_used_atretained worktree key does not match its stublegacy worktree registry reappeared after migration; update Delta before continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa Display implementation returned an error unexpectedlyErrorKeyleaf_decordotted_decor",0x21,8,0);
            if (SUB168(*(unsigned __int128 *)v5,0) & 1)
              return SUB168(*(unsigned __int128 *)v5,8);
          }
          __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage12table_exists(&v15,v36,*(unsigned long *)(v38 + 0x18),"app_shared_worktreesapp_retained_worktreesapp_worktree_historiesapp_worktreesSELECT history_id, state, last_used_at, repository_id, cloud_worktree_id\n             FROM app_worktrees WHERE state IS NOT NULL ORDER BY history_idworktree residency requires migration; open the database for writing with this version of DeltaSELECT cloud_worktree_id FROM app_worktrees WHERE history_id = ?worktree history is not retained or mountedcloud_worktree_idUPDATE app_worktrees SET cloud_worktree_id = ? WHERE history_id = ?worktree history already has another Cloud identitySELECT history_id FROM app_worktrees WHERE history_id = ? AND state IS NOT NULLCREATE TABLE IF NOT EXISTS app_worktrees (\n            history_id BLOB PRIMARY KEY NOT NULL,\n            repository_id BLOB NOT NULL,\n            cloud_worktree_id TEXT UNIQUE,\n            last_used_at INTEGER,\n            state BLOB,\n            CHECK ((last_used_at IS NULL) = (state IS NULL))\n        )history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE app_worktrees SET state = NULL, last_used_at = NULL\n         WHERE history_id = ? AND last_used_at = ? AND state = ?worktree_mount_schema_versionSELECT history_id, repository_id, cloud_worktree_id FROM app_worktree_historiesSELECT history_id, timeline_id, last_used_at, state FROM app_retained_worktrees\n             ORDER BY history_id, timeline_idDROP TABLE app_retained_worktreesDROP TABLE app_worktree_historiesSELECT history_id, timeline_id, cloud_worktree_id, state FROM app_shared_worktrees ORDER BY history_id, timeline_idDROP TABLE app_shared_worktreeslegacy registry key does not match its stublast_used_atretained worktree key does not match its stublegacy worktree registry reappeared after migration; update Delta before continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa Display implementation returned an error unexpectedlyErrorKeyleaf_decordotted_decor",0x14);
          if (!(v15 & 1)) {
            if (v85 == 1) {
              v35 = (void *)v30[4];
              (*v35)(&v15,v36,"SELECT history_id, timeline_id, cloud_worktree_id, state FROM app_shared_worktrees ORDER BY history_id, timeline_idDROP TABLE app_shared_worktreeslegacy registry key does not match its stublast_used_atretained worktree key does not match its stublegacy worktree registry reappeared after migration; update Delta before continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa Display implementation returned an error unexpectedlyErrorKeyleaf_decordotted_decor",0x73,8,0);
              v17 = CONCAT62(v86,CONCAT11(v85,v15));
              v31 = (long *)CONCAT71(v88,v87);
              if (v17 == -1)
                return v31;
              v34 = CONCAT71(v90,v89);
              *(unsigned int *)&v6[8] = v91;
              *(unsigned long *)v6 = v34;
              ((unsigned int *)&v25)[1] = v92;
              v43 = CONCAT71(v94,v93);
              v32 = &v31[v34 * 5];
              *(unsigned long *)&v24[8] = (unsigned long)v31;
              *(unsigned long *)v24 = (unsigned long)v31;
              v42 = v31;
              v44 = v17;
              v45 = v32;
              if (v34) {
                do {
                  v39 = &v31[5];
                  v34 = *v31;
                  *(unsigned __int128 *)v21 = *(char (*)[16])&v31[1];
                  v46 = v31[3];
                  v47 = (long *)v31[4];
                  if (v34 == -1) goto label_102f755b8;
                  v50 = (unsigned int)((unsigned long)v34 >> 0x20);
                  v49 = (unsigned short)((unsigned long)v34 >> 0x10);
                  v48 = (char)((unsigned long)v34 >> 8);
                  v18 = v34;
                  v53 = SUB164(*(unsigned __int128 *)v21,0xc);
                  v52 = SUB164(*(unsigned __int128 *)v21,8);
                  v51 = SUB168(*(unsigned __int128 *)v21,0);
                  v55 = (unsigned int)((unsigned long)v46 >> 0x20);
                  v54 = (unsigned int)v46;
                  v56 = v47;
                  __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(&v23,&v18,(char *)0x107e6bb43,5);
                  v33 = v23;
                  v31 = (long *)CONCAT71(v119,v118);
                  if (v23 == (long *)0xffffffffffffffff) {
label_102f75898:
                    *(unsigned long *)&v24[8] = (unsigned long)v39;
                    goto label_102f7585c;
                  }
                  __RNvYNtNtCs22YO9kUvf1T_14worktree_mount16worktree_storage19LegacyRegistryEntryNtCscrEF41KkH36_9versioned9Versioned21deserialize_versionedB6_(&v15,v31,CONCAT71(v121,v120));
                  v3 = (long *)CONCAT62(v86,CONCAT11(v85,v15));
                  if (v87 == 2) {
                    *(unsigned long *)&v24[8] = (unsigned long)v39;
                    v30 = v31;
label_102f75714:
                    v31 = v3;
                    if (v33)
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v30,v33,1);
                    goto label_102f7585c;
                  }
                  v73 = v105;
                  v72 = v104;
                  v75 = v107;
                  v74 = v106;
                  v77 = v109;
                  v76 = v108;
                  v79 = v111;
                  v78 = v110;
                  v81 = v113;
                  v80 = v112;
                  v82 = v114;
                  v83 = v116;
                  v27 = v115;
                  v84 = v117;
                  v60 = v89;
                  v59 = v88;
                  v22 = (char)v91;
                  v61 = v90;
                  v62 = CONCAT43(v92,SUB43(v91,1));
                  v28 = v93;
                  v64 = v95;
                  v63 = v94;
                  v66 = v97;
                  v65 = v96;
                  v68 = v99;
                  v67 = v98;
                  v71 = v103;
                  v70 = v102;
                  v26 = v101;
                  v69 = v100;
                  v57 = (unsigned int)((undefined6)v86 >> 0x10);
                  v16 = (int)v3;
                  v58 = v87;
                  if (v33)
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,v33,1);
                  __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(&v15,&v18,"history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE app_worktrees SET state = NULL, last_used_at = NULL\n         WHERE history_id = ? AND last_used_at = ? AND state = ?worktree_mount_schema_versionSELECT history_id, repository_id, cloud_worktree_id FROM app_worktree_historiesSELECT history_id, timeline_id, last_used_at, state FROM app_retained_worktrees\n             ORDER BY history_id, timeline_idDROP TABLE app_retained_worktreesDROP TABLE app_worktree_historiesSELECT history_id, timeline_id, cloud_worktree_id, state FROM app_shared_worktrees ORDER BY history_id, timeline_idDROP TABLE app_shared_worktreeslegacy registry key does not match its stublast_used_atretained worktree key does not match its stublegacy worktree registry reappeared after migration; update Delta before continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa Display implementation returned an error unexpectedlyErrorKeyleaf_decordotted_decor",10);
                  v34 = CONCAT62(v86,CONCAT11(v85,v15));
                  v33 = (long *)CONCAT71(v88,v87);
                  v31 = v33;
                  if (v34 == -1) goto label_102f7584c;
                  v88 = v72;
                  v87 = v71;
                  v86 = (undefined6)((undefined7)v70 >> 8);
                  v85 = (unsigned char)v70;
                  v15 = v26;
                  if ((CONCAT71(v90,v89) != 0x10) || (*v33 != CONCAT62(v86,(short)CONCAT71(v70,v26)) || v33[1] != CONCAT71(v72,v71))) {
                    *(unsigned long *)&v24[8] = (unsigned long)v39;
                    if (v34)
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1); // crossjump-dupe
                    goto label_102f75970;
                  }
                  if (v34)
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1);
                  __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(v20,&v18,"timeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE app_worktrees SET state = NULL, last_used_at = NULL\n         WHERE history_id = ? AND last_used_at = ? AND state = ?worktree_mount_schema_versionSELECT history_id, repository_id, cloud_worktree_id FROM app_worktree_historiesSELECT history_id, timeline_id, last_used_at, state FROM app_retained_worktrees\n             ORDER BY history_id, timeline_idDROP TABLE app_retained_worktreesDROP TABLE app_worktree_historiesSELECT history_id, timeline_id, cloud_worktree_id, state FROM app_shared_worktrees ORDER BY history_id, timeline_idDROP TABLE app_shared_worktreeslegacy registry key does not match its stublast_used_atretained worktree key does not match its stublegacy worktree registry reappeared after migration; update Delta before continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa Display implementation returned an error unexpectedlyErrorKeyleaf_decordotted_decor",0xb);
                  v34 = *(unsigned long *)v20;
                  v33 = (long *)*(unsigned long *)&v20[8];
                  v31 = (long *)*(unsigned long *)&v20[8];
                  if (*(unsigned long *)v20 == -1) goto label_102f7584c;
                  __RNvYNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtCscrEF41KkH36_9versioned9Versioned21deserialize_versionedCs22YO9kUvf1T_14worktree_mount(&v15,*(unsigned long *)&v20[8],v124);
                  v12 = v88;
                  v11 = v87;
                  v31 = (long *)CONCAT62(v86,CONCAT11(v85,v15));
                  if (v87 == 2) {
                    *(unsigned long *)&v24[8] = (unsigned long)v39;
                    if (v34)
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1);
                    goto label_102f75854;
                  }
                  v14 = v92;
                  v13 = (char)v91;
                  v7 = CONCAT17((char)v91,v90);
                  v4 = CONCAT17(v89,v88);
                  v10 = (unsigned int)v91 >> 8;
                  v123 = v92;
                  v118 = v87;
                  v122 = v91;
                  v121 = v90;
                  v120 = v89;
                  v119 = v88;
                  memcpy(&v2[1],&v61,7);
                  v2[0] = v60;
                  v2[8] = v22;
                  memcpy(&v2[9],&v62,7);
                  v88 = v59;
                  v87 = v58;
                  v86 = (undefined6)(CONCAT44(v57,v16) >> 0x10);
                  v85 = (unsigned int)v16 >> 8;
                  v15 = v16;
                  v92 = (unsigned int)((undefined7)v62 >> 0x18);
                  v91 = SUB164(*(unsigned __int128 *)v2,8);
                  v23 = v31;
                  if (((long *)CONCAT62(v86,(short)v16) != v31) || (v11 != v58)) {
                    *(unsigned long *)&v24[8] = (unsigned long)v39;
                    v89 = v60;
                    v90 = v61;
                    if (v34) {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1);
                    }
label_102f75970:
                    v31 = (long *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs22YO9kUvf1T_14worktree_mount("legacy registry key does not match its stublast_used_atretained worktree key does not match its stublegacy worktree registry reappeared after migration; update Delta before continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa Display implementation returned an error unexpectedlyErrorKeyleaf_decordotted_decor",0x2b);
label_102f75854:
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4stub4StubNtNtBG_8worktree8WorktreeEECs22YO9kUvf1T_14worktree_mount(&v16);
label_102f7585c:
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowECs22YO9kUvf1T_14worktree_mount(&v18);
                    __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(v24);
                    v36 = *v25;
                    *v25 = v36 + -1;
                    if (!(v36 + -1)) {
                      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v25);
                      return v31;
                    }
                    return v31;
                  }
                  if (v11 & 1) // branch-flip
                    v29 = v4 == CONCAT17(v60,v59) && v7 == CONCAT17(v22,v61);
                  else {
                    *(char *)&v123 = (char)v14;
                    v29 = 0;
                    if (CONCAT17(v89,v12) == CONCAT17(v60,v59) && CONCAT17(v13,v90) == CONCAT17(v22,v61))
                      v29 = CONCAT13((char)v123,(undefined3)v10) == (int)v62;
                  }
                  v89 = v60;
                  v90 = v61;
                  v123 = v14;
                  if (v34)
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1);
                  if (!v29) {
                    *(unsigned long *)&v24[8] = (unsigned long)v39;
                    goto label_102f75970;
                  }
                  v31 = (long *)__RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage15ensure_identity(v36,v30,&v26,&v27);
                  if (v31) {
label_102f7584c:
                    *(unsigned long *)&v24[8] = (unsigned long)v39;
                    goto label_102f75854;
                  }
                  __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs22YO9kUvf1T_14worktree_mount(&v15,&v18,"cloud_worktree_idUPDATE app_worktrees SET cloud_worktree_id = ? WHERE history_id = ?worktree history already has another Cloud identitySELECT history_id FROM app_worktrees WHERE history_id = ? AND state IS NOT NULLCREATE TABLE IF NOT EXISTS app_worktrees (\n            history_id BLOB PRIMARY KEY NOT NULL,\n            repository_id BLOB NOT NULL,\n            cloud_worktree_id TEXT UNIQUE,\n            last_used_at INTEGER,\n            state BLOB,\n            CHECK ((last_used_at IS NULL) = (state IS NULL))\n        )history_idworktree_mount::worktree_storage::StoredRetainedWorktreetimeline_idworktree_mount::worktree_storage::LegacyRegistryEntryUPDATE app_worktrees SET state = NULL, last_used_at = NULL\n         WHERE history_id = ? AND last_used_at = ? AND state = ?worktree_mount_schema_versionSELECT history_id, repository_id, cloud_worktree_id FROM app_worktree_historiesSELECT history_id, timeline_id, last_used_at, state FROM app_retained_worktrees\n             ORDER BY history_id, timeline_idDROP TABLE app_retained_worktreesDROP TABLE app_worktree_historiesSELECT history_id, timeline_id, cloud_worktree_id, state FROM app_shared_worktrees ORDER BY history_id, timeline_idDROP TABLE app_shared_worktreeslegacy registry key does not match its stublast_used_atretained worktree key does not match its stublegacy worktree registry reappeared after migration; update Delta before continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa Display implementation returned an error unexpectedlyErrorKeyleaf_decordotted_decor",0x11);
                  v34 = CONCAT62(v86,CONCAT11(v85,v15));
                  v33 = (long *)CONCAT71(v88,v87);
                  v31 = v33;
                  if (v34 == -2) goto label_102f7584c;
                  if (v34 != -1) {
                    __RNvXs12_Csakq3HPjOKnm_10entity_idsNtB6_20OrganizationInviteIdNtNtNtCs8Mbv00yxnRz_4core3str6traits7FromStr8from_str(&v15,v33,CONCAT71(v90,v89));
                    if (v15 != 1) { // branch-flip
                      v31 = (long *)__RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage18set_cloud_identity(v36,v30,&v26,CONCAT71(v90,v89),CONCAT44(v92,v91));
                      if (!v31) {
                        if (v34)
                          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1);
                        goto label_102f75548;
                      }
                      *(unsigned long *)&v24[8] = (unsigned long)v39;
                    }
                    else {
                      *(unsigned long *)&v24[8] = (unsigned long)v39;
                      v31 = (long *)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshzAZL2CbgnI_4ulid6base3211DecodeErrorE4fromCs22YO9kUvf1T_14worktree_mount(v85);
                    }
                    if (v34)
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v34,1);
                    goto label_102f75854;
                  }
label_102f75548:
                  v102 = v70;
                  v101 = v26;
                  v104 = v72;
                  v103 = v71;
                  v106 = v74;
                  v105 = v73;
                  v108 = v76;
                  v107 = v75;
                  v110 = v78;
                  v109 = v77;
                  v112 = v80;
                  v111 = v79;
                  v114 = v82;
                  v113 = v81;
                  v86 = (undefined6)(CONCAT44(v57,v16) >> 0x10);
                  v85 = (unsigned int)v16 >> 8;
                  v15 = v16;
                  v88 = v59;
                  v87 = v58;
                  v90 = v61;
                  v89 = v60;
                  v92 = (unsigned int)((undefined7)v62 >> 0x18);
                  v91 = (unsigned int)CONCAT71(v62,v22);
                  v96 = v65;
                  v95 = v64;
                  v94 = v63;
                  v93 = v28;
                  v100 = v69;
                  v99 = v68;
                  v98 = v67;
                  v97 = v66;
                  v31 = (long *)__RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage17migrate_residency(v36,v35,v30[8],&v15,a1);
                  if (v31) goto label_102f75898;
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowECs22YO9kUvf1T_14worktree_mount(&v18);
                  v31 = v39;
                } while (v39 != v32);
                v39 = v32;
label_102f755b8:
                *(unsigned long *)&v24[8] = (unsigned long)v39;
              }
              __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(v24);
              v34 = *v25;
              *v25 = v34 + -1;
              if (!(v34 + -1))
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v25);
              *(unsigned __int128 *)v5 = (*(void *)v30[8])(v36,"DROP TABLE app_shared_worktreeslegacy registry key does not match its stublast_used_atretained worktree key does not match its stublegacy worktree registry reappeared after migration; update Delta before continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa Display implementation returned an error unexpectedlyErrorKeyleaf_decordotted_decor",0x1f,8,0);
              if (SUB168(*(unsigned __int128 *)v5,0) == 1)
                return SUB168(*(unsigned __int128 *)v5,8);
            }
            __RNvCs22YO9kUvf1T_14worktree_mount16load_table_state(&v15,v36,v38);
            v31 = (long *)CONCAT62(v86,CONCAT11(v85,v15));
            if (!v31)
              return (long *)CONCAT71(v88,v87);
            v61 = v90;
            v60 = v89;
            v62 = (undefined7)(CONCAT44(v92,v91) >> 8);
            v22 = (char)v91;
            v63 = v94;
            v28 = v93;
            v65 = v96;
            v64 = v95;
            v67 = v98;
            v66 = v97;
            v69 = v100;
            v68 = v99;
            v57 = (unsigned int)((undefined6)v86 >> 0x10);
            v16 = (int)v31;
            v59 = v88;
            v58 = v87;
            v38 = (long)v31 + (long)(long *)CONCAT71(v88,v87) + 1;
            v34 = *v31;
            v37 = CONCAT17(-(0 <= v34),CONCAT16(-('\0' <= (char)((unsigned long)v34 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v34 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v34 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v34 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v34 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v34 >> 8)),-('\0' <= (char)v34)))))))) & 0x8080808080808080;
            v88 = (undefined7)(v37 >> 8);
            v87 = v37;
            v90 = (undefined7)((unsigned long)&v31[1] >> 8);
            v89 = (unsigned char)&v31[1];
            v94 = v62;
            v93 = v22;
            do {
              do {
                v92 = (unsigned int)((unsigned long)v38 >> 0x20);
                v91 = (unsigned int)v38;
                *(unsigned __int128 *)v5 = __RNvXsG_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_4IterNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyNtBM_19WorktreeMountRecordENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4nextBM_(&v15);
                v34 = SUB168(*(unsigned __int128 *)v5,8);
                v38 = CONCAT44(v92,v91);
                if (!SUB168(*(unsigned __int128 *)v5,0)) {
                  __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyNtBR_19WorktreeMountRecordEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBR_(&v16);
                  __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb5delta17LocalRepositoryIdbEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(&v28);
                  return (long *)__RNvNtNtCs3D23YHuNlAj_7deltadb7storage8app_meta13write_version(v36,v30,"worktree_mount_schema_versionSELECT history_id, repository_id, cloud_worktree_id FROM app_worktree_historiesSELECT history_id, timeline_id, last_used_at, state FROM app_retained_worktrees\n             ORDER BY history_id, timeline_idDROP TABLE app_retained_worktreesDROP TABLE app_worktree_historiesSELECT history_id, timeline_id, cloud_worktree_id, state FROM app_shared_worktrees ORDER BY history_id, timeline_idDROP TABLE app_shared_worktreeslegacy registry key does not match its stublast_used_atretained worktree key does not match its stublegacy worktree registry reappeared after migration; update Delta before continuingemptyDuplicateKeytableDottedKeyExtendWrongTypeactualOutOfRangeRecursionLimitExceededDecordefaultprefixsuffixa Display implementation returned an error unexpectedlyErrorKeyleaf_decordotted_decor",0x1d,3);
                }
              } while (*(char *)(v34 + 200) == '\x02');
              v17 = *(long *)(v34 + 0x100);
              v42 = *(long **)(v34 + 0x108);
              *(unsigned __int128 *)v5 = *(char (*)[16])(v34 + 0x138);
              v51 = SUB168(*(unsigned __int128 *)v5,8);
              v50 = SUB164(*(unsigned __int128 *)v5,4);
              v49 = SUB162(*(unsigned __int128 *)v5,2);
              v48 = SUB161(*(unsigned __int128 *)v5,1);
              v18 = SUB161(*(unsigned __int128 *)v5,0);
              v31 = (long *)__RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage15ensure_identity(v36,v30,&v17,&v18);
              v38 = CONCAT44(v92,v91);
            } while (!v31);
            __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyNtBR_19WorktreeMountRecordEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBR_(&v16);
            __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb5delta17LocalRepositoryIdbEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs22YO9kUvf1T_14worktree_mount(&v28);
            return v31;
          }
        }
      }
    }
  }
  return (long *)CONCAT71(v88,v87);
}
