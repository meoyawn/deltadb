// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::thread_upload::shared_thread_name
// Address: 0x100465038; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs8hsSsqM5tuH_9delta_app13thread_upload18shared_thread_name(unsigned long *a0,unsigned long a1,unsigned long a2)
{
  unsigned long v1; // stack - 0x50 | x24
  unsigned int v2; // stack - 0x60 | w8
  long v3; // x0 | x20
  unsigned int v4; // stack - 0x5c
  unsigned long v5; // stack - 0x58 | x21
  unsigned long v6; // stack - 0x50 | x22 | x24
  unsigned long v7; // stack - 0x48 | x23
  
  __RNvMsa_NtCsf6Ugp14WWaS_9delta_app9workspaceNtB5_9Workspace7join_id(&v2);
  if (v2 & 1) {
    v1 = v6;
    v3 = __RNvMsa_NtCsf6Ugp14WWaS_9delta_app9workspaceNtB5_9Workspace10get_thread(a1,a2);
    if ((v3) && (*(long *)(v3 + 0x3f8) != -1)) {
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v2,v3 + 0x3f8);
      v3 = CONCAT44(v4,v2);
      if (v3 == -1) goto label_1004650dc;
      if (SUB168(__RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs8hsSsqM5tuH_9delta_app(v5,v6),8)) {
        a0[3] = v5;
        a0[4] = v6;
        *a0 = v1;
        a0[1] = v7;
        goto label_1004650dc;
      }
      if (v3)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v3,1);
    }
  }
  v3 = -1;
label_1004650dc:
  a0[2] = v3;
  return;
}
