// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::subagent_view::SubagentView>::build_context_window_menu
// Address: 0x1010ae320; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMNtCs8hsSsqM5tuH_9delta_app13subagent_viewNtB2_12SubagentView25build_context_window_menu(unsigned long a0,unsigned long a1,unsigned long a2,unsigned long a3) // return-dupe x2
{
  long v1; // x0
  char v2 [16]; // q0 | stack - 0x48 | stack - 0x4c | stack - 0x50 | stack - 0x80
  int v3; // stack - 0x60 | stack - 0x90 | w23
  int v4; // stack - 0x60 | w23
  char *v5; // sp | stack - 0x70
  unsigned char v6; // stack - 0x61 | w8
  long v7; // tmp_ldxn | x8
  unsigned int v8; // stack - 0x5c | stack - 0x8c
  unsigned int v9; // stack - 0x58 | stack - 0x88
  unsigned int v10; // stack - 0x54 | stack - 0x84
  unsigned int v11; // stack - 0x50 | stack - 0x80
  char v12 [12]; // stack - 0x7c
  unsigned int v13; // stack - 0x5c
  unsigned int v14; // stack - 0x58
  unsigned int v15; // stack - 0x54
  unsigned int v16; // stack - 0x50
  unsigned int v17; // stack - 0x4c
  unsigned long v18; // stack - 0x48
  
  __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&v4);
  if (!v4) {
    __RINvMs6_NtNtCsEUXNfmgVVH_2ui10components12context_menuNtB6_11ContextMenu16build_persistentNCNvMNtCs8hsSsqM5tuH_9delta_app13subagent_viewNtB1v_12SubagentView25build_context_window_menu0EB1x_(a0,a2,a3,a1); // tail-call
    return;
  }
  v9 = v14;
  v8 = v13;
  v10 = v15;
  *(unsigned int *)&v2[4] = v17;
  *(unsigned int *)v2 = v16;
  *(unsigned long *)&v2[8] = v18;
  v12._0_12_ = SUB1612(*(unsigned __int128 *)v2,4);
  v11 = v16;
  __RINvMs6_NtNtCsEUXNfmgVVH_2ui10components12context_menuNtB6_11ContextMenu16build_persistentNCNvMNtCs8hsSsqM5tuH_9delta_app13subagent_viewNtB1v_12SubagentView25build_context_window_menu0EB1x_(a0,a2,a3,a1);
  v3 = v4;
  v6 = 0;
  v13 = (unsigned int)((unsigned long)&v5 >> 0x20);
  v4 = (int)&v5;
  v15 = (unsigned int)((unsigned long)a0 >> 0x20);
  v14 = (unsigned int)a0;
  v17 = (unsigned int)((unsigned long)&v6 >> 0x20);
  v16 = SUB84(&v6,0);
  v5 = &v3;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(a3,a0,0x107bbc2b8,0x29,&v4,0x109578638);
  if (!(v6 & 1))
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(s_109577ae0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v3);
  v1 = CONCAT44(v10,v9);
  if (v1 == -1)
    return;
  v7 = *(long *)(v1 + 8);
  *(long *)(v1 + 8) = v7 + -1;
  LORelease();
  if (v7 != 1)
    return;
  DataMemoryBarrier(2,1);
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,0x50,8);
  return;
}
