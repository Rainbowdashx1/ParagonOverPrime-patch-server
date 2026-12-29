// Entry: 141a04910
// Requested addresses: 141a04945
// Status: ok

void FUN_141a04910(longlong param_1,undefined8 param_2,undefined8 param_3,undefined8 param_4)

{
  undefined8 *puVar1;
  undefined8 uVar2;
  undefined8 uVar3;
  undefined8 unaff_RBX;
  undefined1 auStackX_10 [24];
  
  FUN_1415afe00(*(undefined8 *)(param_1 + 0x298),3);
  FUN_1415afe00(*(undefined8 *)(param_1 + 0x290),3);
  uVar3 = FUN_1414e04a0(param_1);
  uVar3 = FUN_141a5bcd0(uVar3);
  puVar1 = (undefined8 *)FUN_141d7df70(auStackX_10,&UNK_144b7e290,1,param_4,unaff_RBX);
  uVar2 = FUN_141a48be0(*puVar1);
  FUN_141a71cf0(uVar3,uVar2);
  return;
}


