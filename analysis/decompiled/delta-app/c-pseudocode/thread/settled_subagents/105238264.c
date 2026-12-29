// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread::settled_subagents::prepare_settled_subagents_table
// Address: 0x105238264; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

long __RNvNtCsd3o7nXBhynO_6thread17settled_subagents31prepare_settled_subagents_table(void)
{
  long v1; // stack - 0x30 | x19
  void *v2; // pc | x20
  unsigned __int128 v3; // x1:x0
  long v4; // stack - 0x28 | x0 | x1
  
  __RNvMsf_NtCs3D23YHuNlAj_7deltadb7storageNtB5_18StorageTransaction7sql_mut(&v1);
  if (v1) {
    v2 = *(void **)(v4 + 0x40);
    v3 = (*v2)(v1,"CREATE TABLE IF NOT EXISTS app_settled_subagents (\n            child TEXT PRIMARY KEY NOT NULL,\n            thread_id TEXT NOT NULL,\n            version TEXT NOT NULL,\n            last_used_ms INTEGER NOT NULL\n        ) WITHOUT ROWIDSELECT 1 FROM sqlite_master WHERE type = \'table\' AND name = \'app_settled_subagents\'SELECT child, thread_id, version, last_used_ms FROM app_settled_subagentsINSERT INTO app_settled_subagents (child, thread_id, version, last_used_ms)\n         VALUES (?, ?, ?, ?)\n         ON CONFLICT(child) DO UPDATE SET\n            thread_id = excluded.thread_id,\n            version = excluded.version,\n            last_used_ms = excluded.last_used_msUPDATE app_settled_subagents SET last_used_ms = MAX(last_used_ms, ?) WHERE child = ?DELETE FROM app_settled_subagents WHERE child = ?SELECT 1 FROM app_settled_subagents WHERE child = ? AND version = ?DROP TABLE IF EXISTS app_idle_subagent_checkoutsAssistantUnknownFragmentIdinsertion_idoffsetScratchStartbuffer_idEndfragment_id",0xe9,8,0);
    v4 = SUB168(v3,8);
    if (SUB168(v3,0) != 1 || !v4) {
      v3 = (*v2)(v1,"DROP TABLE IF EXISTS app_idle_subagent_checkoutsAssistantUnknownFragmentIdinsertion_idoffsetScratchStartbuffer_idEndfragment_id",0x30,8,0);
      v4 = SUB168(v3,8);
      if (!(SUB168(v3,0) & 1))
        v4 = 0;
    }
  }
  return v4;
}
