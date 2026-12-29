// Entry: 143ac70a0
// Status: ok

void FUN_143ac70a0(longlong *param_1,longlong param_2)

{
  *(ulonglong *)(param_2 + 0x20) =
       (ulonglong)(*(longlong *)(param_2 + 0x20) != 0) + *(longlong *)(param_2 + 0x20);
                    /* WARNING: Could not recover jumptable at 0x000143ac70b8. Too many branches */
                    /* WARNING: Treating indirect jump as call */
  (**(code **)(*param_1 + 0x418))();
  return;
}


