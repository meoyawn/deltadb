// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::thread_list::ThreadList>::scroll_to_thread
// Address: 0x1007a6ca0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMsc_NtCs8hsSsqM5tuH_9delta_app11thread_listNtB5_10ThreadList16scroll_to_thread(void *a0,unsigned long a1)
{
  int v1 [5]; // stack - 0x34 | w8
  long v2; // x1 | x20
  unsigned __int128 v3; // x1:x0
  
  v3 = __RNvMsc_NtCs8hsSsqM5tuH_9delta_app11thread_listNtB5_10ThreadList20row_index_for_thread(((unsigned long *)a0)[0x9f],((unsigned long *)a0)[0xa0],a1);
  v2 = SUB168(v3,8);
  if (SUB168(v3,0) != 1)
    return;
  __RNvMs3_NtNtCsknDSj2gI8Pz_4gpui8elements4listNtB5_9ListState15bounds_for_item(v1,(long)a0 + 0x658,v2);
  if (v1[0]) {
    __RNvMs3_NtNtCsknDSj2gI8Pz_4gpui8elements4listNtB5_9ListState21scroll_to_reveal_item((long)a0 + 0x658,v2); // tail-call
    return;
  }
  __RNvMs3_NtNtCsknDSj2gI8Pz_4gpui8elements4listNtB5_9ListState9scroll_to(0,(long)a0 + 0x658,v2 - (unsigned long)(v2 != 0)); // tail-call
  return;
}
