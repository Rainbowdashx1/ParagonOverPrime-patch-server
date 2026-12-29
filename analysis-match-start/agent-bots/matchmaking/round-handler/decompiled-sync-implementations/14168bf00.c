// Function: FUN_14168bf00
// Entry: 14168bf00
// Status: ok

void FUN_14168bf00(longlong param_1)

{
  undefined8 *puVar1;
  undefined8 *puVar2;
  undefined8 *puVar3;
  int iVar4;
  undefined8 uStackX_8;
  longlong lStack_28;
  undefined8 uStack_20;
  longlong alStack_18 [2];
  
  FUN_140825b80((longlong *)(param_1 + 0x248));
  lStack_28 = 0;
  uStack_20 = 0;
  puVar3 = *(undefined8 **)(param_1 + 0x248);
  puVar1 = puVar3 + *(int *)(param_1 + 0x250);
  for (; puVar3 != puVar1; puVar3 = puVar3 + 1) {
    uStackX_8 = *puVar3;
    puVar2 = (undefined8 *)FUN_141d8d130(&uStackX_8,alStack_18);
    iVar4 = *(int *)(puVar2 + 1) + -1;
    if (*(int *)(puVar2 + 1) == 0) {
      iVar4 = 0;
    }
    FUN_141c42e00(&lStack_28,*puVar2,iVar4);
    if (alStack_18[0] != 0) {
      FUN_141ca4720();
    }
    FUN_141c42d60(&lStack_28,&UNK_144aa4958,2);
  }
  if (lStack_28 != 0) {
    FUN_141ca4720(lStack_28);
  }
  return;
}


