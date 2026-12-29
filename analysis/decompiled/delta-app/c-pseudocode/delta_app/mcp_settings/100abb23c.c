// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::mcp_settings::McpSettingsPage>::new
// Address: 0x100abb23c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs1_NtCs8hsSsqM5tuH_9delta_app12mcp_settingsNtB5_15McpSettingsPage3new(unsigned long *a0,struct_16 *a1,unsigned long a2)
{
  unsigned long v1; // d0 | stack - 0xf8
  char (*v2)[16]; // x0 | x22
  char v3 [16]; // d0 | q0 | x1:x0
  unsigned long v4; // q0 | stack - 0xf0
  char v5 [16]; // d1 | q0 | q1 | ram 0x107801850 | stack - 0xe8
  unsigned long v6; // d0 | stack - 0xd8
  unsigned long v7; // q0 | stack - 0xd0
  char v8; // stack - 0xc8
  undefined7 v9; // stack - 0xc7
  unsigned long v10; // q1 | stack - 0xc0
  char v11; // stack - 0xb8
  undefined7 v12; // stack - 0xb7
  unsigned long v13; // q0 | stack - 0xb0
  char v14; // stack - 0xa8
  undefined7 v15; // stack - 0xa7
  unsigned long v16; // q1 | stack - 0xa0
  unsigned long v17; // d0 | stack - 0x98
  unsigned long v18; // d0 | q0 | stack - 0x90
  unsigned long v19; // d1 | q0 | stack - 0x88
  struct_16 v20; // d0 | q1 | stack - 0x80
  char (*v21)[16]; // q0 | stack - 0x70 | x0 | x22
  unsigned int v22; // stack - 0x68
  unsigned int v23; // stack - 0x64
  unsigned long v24; // q1 | stack - 0x60
  unsigned long v25; // d0 | stack - 0x58
  unsigned long v26; // q0 | stack - 0x50
  char v27; // stack - 0x48
  undefined7 v28; // stack - 0x47
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v2 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x40,8);
  if (v2) {
    *(unsigned long *)v2[1] = 0;
    *(unsigned long *)&v2[1][8] = 0;
    *(unsigned long *)&v3[8] = 1;
    *(unsigned long *)v3 = 1;
    *v2 = *(unsigned __int128 *)v3;
    *(unsigned __int128 *)v3 = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCs8hsSsqM5tuH_9delta_app12mcp_settings15McpSettingsPageE7observeNtNtCsf6Ugp14WWaS_9delta_app13cloud_session12CloudSessionNCNvMs1_BV_BT_3new0EBX_(a2,a1);
    __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(*(unsigned __int128 *)v3,0),SUB168(*(unsigned __int128 *)v3,8));
    *(unsigned __int128 *)v3 = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCs8hsSsqM5tuH_9delta_app12mcp_settings15McpSettingsPageE14observe_globalNtCse8sEpx4w0MC_14delta_settings8SettingsNCNvMs1_BV_BT_3news_0EBX_(a2);
    __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(*(unsigned __int128 *)v3,0),SUB168(*(unsigned __int128 *)v3,8));
    v18 = a1->field_0x0;
    v19 = a1->field_0x8;
    v20 = a1[1];
    v1 = 0;
    v4 = 1;
    memcpy(&v5,&dat_107801850,0x10);
    v21 = v2;
    v27 = 0;
    v14 = 0xff;
    v22 = 0;
    v8 = 0xff;
    v11 = 0xff;
    __RNvMs1_NtCs8hsSsqM5tuH_9delta_app12mcp_settingsNtB5_15McpSettingsPage19refresh_mcp_servers(&v1,a2);
    a0[0x10] = v20.field_0x8;
    a0[0x11] = (unsigned long)v21;
    a0[0x12] = CONCAT44(v23,v22);
    a0[0x13] = v24;
    a0[0x14] = v25;
    a0[0x15] = v26;
    a0[0x16] = CONCAT71(v28,v27);
    a0[8] = CONCAT71(v12,v11);
    a0[9] = v13;
    a0[10] = CONCAT71(v15,v14);
    a0[0xb] = v16;
    a0[0xc] = v17;
    a0[0xd] = v18;
    a0[0xe] = v19;
    a0[0xf] = v20.field_0x0;
    *a0 = v1;
    a0[1] = v4;
    a0[2] = *(unsigned long *)v5;
    a0[3] = *(unsigned long *)&v5[8];
    a0[4] = v6;
    a0[5] = v7;
    a0[6] = CONCAT71(v9,v8);
    a0[7] = v10;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x40); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
