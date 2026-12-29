// Entry: 141f6db20
// Requested addresses: 141f6db20
// Status: ok

longlong FUN_141f6db20(longlong param_1,undefined8 param_2)

{
  longlong lVar1;
  undefined8 *puVar2;
  undefined2 *puVar3;
  undefined2 *puVar4;
  undefined8 uStackX_10;
  longlong alStack_28 [2];
  longlong alStack_18 [2];
  
  uStackX_10 = param_2;
  lVar1 = FUN_141e0deb0(*(undefined8 *)(param_1 + 0x10),param_2,1);
  if (lVar1 == 0) {
    puVar2 = (undefined8 *)FUN_141f6f7a0(param_1,alStack_18,0,0);
    puVar4 = &DAT_1444f7a80;
    if (*(int *)(puVar2 + 1) == 0) {
      puVar3 = &DAT_1444f7a80;
    }
    else {
      puVar3 = (undefined2 *)*puVar2;
    }
    puVar2 = (undefined8 *)FUN_141d8d130(&uStackX_10,alStack_28);
    if (*(int *)(puVar2 + 1) != 0) {
      puVar4 = (undefined2 *)*puVar2;
    }
    FUN_141d26a00(&UNK_1444f7ad8,0x536,&UNK_144f3e5c0,puVar4,puVar3);
    if (alStack_28[0] != 0) {
      FUN_141ca4720();
    }
    if (alStack_18[0] != 0) {
      FUN_141ca4720();
    }
    func_0x000141d29aa0();
  }
  return lVar1;
}


