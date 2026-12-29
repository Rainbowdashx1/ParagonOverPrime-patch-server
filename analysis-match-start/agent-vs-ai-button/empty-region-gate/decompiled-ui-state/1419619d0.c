// Entry: 1419619d0
// Requested addresses: 1419619d0
// Status: ok

void FUN_1419619d0(longlong param_1)

{
  longlong *plVar1;
  longlong lVar2;
  undefined8 uVar3;
  longlong *plVar4;
  undefined8 *puVar5;
  int iVar6;
  undefined8 *puVar7;
  longlong lStack_58;
  int iStack_50;
  undefined4 uStack_4c;
  undefined8 uStack_48;
  int iStack_40;
  undefined4 uStack_3c;
  
  *(bool *)(param_1 + 0x340) = *(char *)(param_1 + 0x340) == '\0';
  lVar2 = FUN_14153d080();
  if (lVar2 != 0) {
    uVar3 = FUN_141534060(lVar2,&uStack_48);
    FUN_14194ba40(0x145d75170,*(undefined1 *)(param_1 + 0x340),uVar3);
  }
  plVar1 = (longlong *)(param_1 + 0x330);
  puVar7 = (undefined8 *)*plVar1;
  puVar5 = puVar7 + (longlong)*(int *)(param_1 + 0x338) * 2;
  for (; puVar7 != puVar5; puVar7 = puVar7 + 2) {
    lStack_58 = 0;
    iStack_50 = *(int *)(puVar7 + 1);
    uVar3 = *puVar7;
    if (iStack_50 == 0) {
      uStack_4c = 0;
    }
    else {
      FUN_1408132f0(&lStack_58,iStack_50,0);
      func_0x0001443f7454(lStack_58,uVar3);
    }
    lVar2 = lStack_58;
    uStack_48 = 0;
    iStack_40 = iStack_50;
    if (iStack_50 == 0) {
      uStack_3c = 0;
    }
    else {
      FUN_1408132f0(&uStack_48,iStack_50,0);
      func_0x0001443f7454(uStack_48,lVar2);
    }
    uVar3 = FUN_1414a1d80(param_1);
    FUN_1414be860(uVar3,&uStack_48);
    if (lStack_58 != 0) {
      FUN_141ca4720();
    }
  }
  (**(code **)(**(longlong **)(param_1 + 0x308) + 0x280))(*(longlong **)(param_1 + 0x308),1);
  plVar4 = (longlong *)*plVar1;
  for (iVar6 = *(int *)(param_1 + 0x338); iVar6 != 0; iVar6 = iVar6 + -1) {
    if (*plVar4 != 0) {
      FUN_141ca4720();
    }
    plVar4 = plVar4 + 2;
  }
  *(undefined4 *)(param_1 + 0x338) = 0;
  if (*(int *)(param_1 + 0x33c) != 0) {
    FUN_140813b30(plVar1,0);
  }
  return;
}


