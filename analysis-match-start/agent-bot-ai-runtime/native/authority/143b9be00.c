// Entry: 143b9be00
// Status: ok

undefined8 * FUN_143b9be00(undefined8 *param_1)

{
  undefined8 *puVar1;
  longlong lVar2;
  longlong *plVar3;
  undefined8 *puVar4;
  undefined8 uVar5;
  undefined *puVar6;
  longlong alStack_18 [2];
  
  puVar1 = (undefined8 *)*param_1;
  if (puVar1 == (undefined8 *)0x0) {
    return (undefined8 *)0x0;
  }
  FUN_143387430(puVar1,param_1);
  *(byte *)((longlong)puVar1 + 0x32) = *(byte *)((longlong)puVar1 + 0x32) | 2;
  *puVar1 = &UNK_145414d60;
  puVar1[0x47] = 0;
  puVar1[0x44] = &UNK_1454154c8;
  *(undefined1 *)(puVar1 + 6) = 0;
  *(undefined1 *)((longlong)puVar1 + 0x231) = 1;
  if ((*(uint *)(puVar1 + 1) >> 4 & 1) != 0) {
    lVar2 = FUN_143b9c230();
    if (puVar1[2] == lVar2) {
      plVar3 = (longlong *)FUN_143ad8690();
      lVar2 = plVar3[0x23];
      if (lVar2 == 0) {
        (**(code **)(*plVar3 + 0x3a0))(plVar3);
        lVar2 = plVar3[0x23];
      }
      puVar4 = (undefined8 *)FUN_141f7f4e0(lVar2 + 0x1d0,alStack_18);
      if (*(int *)(puVar4 + 1) == 0) {
        puVar6 = &DAT_1444f7a80;
      }
      else {
        puVar6 = (undefined *)*puVar4;
      }
      uVar5 = FUN_143ac8490();
      uVar5 = FUN_141f7de10(uVar5,0,puVar6,0,0,0);
      puVar1[0x47] = uVar5;
      if (alStack_18[0] != 0) {
        FUN_141ca4720();
      }
      goto LAB_14380f8a4;
    }
  }
  plVar3 = (longlong *)FUN_143b9c230();
  lVar2 = plVar3[0x23];
  if (lVar2 == 0) {
    (**(code **)(*plVar3 + 0x3a0))(plVar3);
    lVar2 = plVar3[0x23];
  }
  puVar1[0x47] = *(undefined8 *)(lVar2 + 0x238);
LAB_14380f8a4:
  func_0x0001433a7d20(puVar1,1);
  *(byte *)((longlong)puVar1 + 0x5b) = *(byte *)((longlong)puVar1 + 0x5b) | 2;
  *(undefined1 *)((longlong)puVar1 + 0x5f) = 1;
  *(undefined4 *)(puVar1 + 0x22) = 0x40400000;
  *(undefined4 *)(puVar1 + 0x21) = 0x42c80000;
  func_0x0001433a8810(puVar1,1);
  *(uint *)(puVar1 + 0x45) = *(uint *)(puVar1 + 0x45) & 0xffffffd8;
  *(uint *)(puVar1 + 0x45) = *(uint *)(puVar1 + 0x45) | 0x10;
  *(byte *)((longlong)puVar1 + 0x5a) = *(byte *)((longlong)puVar1 + 0x5a) | 0x14;
  *(undefined4 *)((longlong)puVar1 + 0x22c) = 0x42800000;
  *(undefined4 *)(puVar1 + 0x4c) = 0x412fd70a;
  *(undefined4 *)(puVar1 + 0x49) = 0;
  *(undefined1 *)((longlong)puVar1 + 0xf2) = 3;
  lVar2 = func_0x0001421c9590(puVar1);
  *(undefined1 *)(lVar2 + 0x31) = 2;
  return puVar1;
}


