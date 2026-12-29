// Function: FUN_141bbd120
// Entry: 141bbd120
// Status: ok

void FUN_141bbd120(longlong *param_1)

{
  longlong lVar1;
  undefined8 uVar2;
  
  lVar1 = *param_1;
  uVar2 = FUN_141f6db20(param_1,uRam00000001460b6778);
                    /* WARNING: Could not recover jumptable at 0x000141bbd156. Too many branches */
                    /* WARNING: Treating indirect jump as call */
  (**(code **)(lVar1 + 0x220))(param_1,uVar2,0);
  return;
}


