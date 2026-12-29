// Entry: 141f84fb0
// Requested addresses: 141f84fb0
// Status: ok

void FUN_141f84fb0(undefined8 param_1,longlong param_2,undefined8 *param_3)

{
  undefined8 uVar1;
  undefined4 uVar2;
  undefined8 *puVar3;
  undefined4 uStack_18;
  
  puVar3 = *(undefined8 **)(param_2 + 0x20);
  uVar1 = *puVar3;
  uVar2 = *(undefined4 *)(puVar3 + 1);
  *(longlong *)(param_2 + 0x20) = (longlong)puVar3 + 0xc;
  uStack_18 = (undefined4)uVar1;
  *param_3 = CONCAT44(uVar2,uStack_18);
  return;
}


