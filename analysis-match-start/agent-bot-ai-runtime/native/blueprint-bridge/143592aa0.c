// Entry: 143592aa0
// Status: ok

void FUN_143592aa0(longlong *param_1,undefined8 *param_2,undefined8 *param_3)

{
  undefined8 uStack_28;
  undefined4 uStack_20;
  undefined8 uStack_18;
  undefined4 uStack_10;
  
  uStack_28 = *param_3;
  uStack_20 = *(undefined4 *)(param_3 + 1);
  uStack_18 = *param_2;
  uStack_10 = *(undefined4 *)(param_2 + 1);
  FUN_1433a6f30(uStack_18,&uStack_18,&uStack_28,0,0,2);
                    /* WARNING: Could not recover jumptable at 0x000143592b07. Too many branches */
                    /* WARNING: Treating indirect jump as call */
  (**(code **)(*param_1 + 0x688))(param_1,param_3);
  return;
}


