// Entry: 143dffc50
// Status: ok

/* WARNING: Removing unreachable block (ram,0x000143d7c81e) */
/* WARNING: Removing unreachable block (ram,0x000143d7c83d) */

undefined8 * FUN_143dffc50(undefined8 *param_1)

{
  longlong *plVar1;
  int iVar2;
  uint uVar3;
  undefined8 *puVar4;
  undefined8 *puVar5;
  undefined8 uVar6;
  longlong lVar7;
  longlong *plVar8;
  longlong lVar9;
  undefined8 uVar10;
  undefined1 auStackX_8 [8];
  undefined4 uStack_1c;
  
  puVar4 = (undefined8 *)*param_1;
  if (puVar4 == (undefined8 *)0x0) {
    return (undefined8 *)0x0;
  }
  FUN_14356da30(puVar4,param_1);
  *(undefined1 *)(puVar4 + 100) = 0xff;
  *(undefined2 *)(puVar4 + 0x57) = 0;
  *puVar4 = &UNK_14567af30;
  puVar4[0x58] = 0;
  puVar4[0x44] = &UNK_14567b750;
  puVar4[0x59] = 0;
  puVar4[0x53] = &UNK_14567b7a8;
  puVar4[0x61] = 0;
  puVar4[0x54] = &UNK_14567b7c0;
  puVar4[0x55] = &UNK_14567b808;
  puVar4[0x56] = &UNK_14567b830;
  puVar4[0x62] = 0;
  puVar4[99] = 0;
  *(uint *)(puVar4 + 0x5a) = *(uint *)(puVar4 + 0x5a) | 0x40;
  puVar5 = (undefined8 *)FUN_141d7e0a0(auStackX_8,&UNK_144ba67b8,1);
  uVar10 = *puVar5;
  uVar6 = FUN_143e19e10();
  lVar7 = FUN_141f1c790(puVar4,uVar10,uVar6,uVar6,1,0);
  puVar4[0x5b] = lVar7;
  plVar1 = (longlong *)(lVar7 + 0xd0);
  plVar8 = (longlong *)FUN_141cb53c0(0,0x30,0);
  if (plVar8 != (longlong *)0x0) {
    *plVar8 = (longlong)&UNK_1444f7988;
    lVar9 = func_0x000141c467c0();
    plVar8[2] = lVar9;
    *plVar8 = (longlong)&UNK_1456817d0;
    FUN_141f88ac0(plVar8 + 3,puVar4);
    *(undefined4 *)(plVar8 + 4) = 0x43d7e1e0;
    *(undefined4 *)((longlong)plVar8 + 0x24) = 1;
    *(undefined4 *)(plVar8 + 5) = 0;
    *(undefined4 *)((longlong)plVar8 + 0x2c) = uStack_1c;
    FUN_140807ca0(plVar1,1);
    (**(code **)(*plVar8 + 0x38))(plVar8,auStackX_8);
    iVar2 = *(int *)(lVar7 + 0xd8);
    *(int *)(lVar7 + 0xd8) = iVar2 + 1;
    if (*(int *)(lVar7 + 0xdc) < iVar2 + 1) {
      FUN_140813630(plVar1,iVar2);
    }
    puVar5 = (undefined8 *)((longlong)iVar2 * 0x10 + *plVar1);
    *puVar5 = plVar8;
    *(undefined4 *)(puVar5 + 1) = 3;
  }
  puVar5 = (undefined8 *)FUN_141d7df70(auStackX_8,&UNK_14567e6d0,1);
  uVar10 = *puVar5;
  uVar6 = FUN_143e191f0();
  uVar10 = FUN_141f1c790(puVar4,uVar10,uVar6,uVar6,1,0);
  uVar3 = *(uint *)(puVar4 + 0x5a);
  puVar4[0x5e] = uVar10;
  *(uint *)(puVar4 + 0x5a) = uVar3 & 0xffffffdf | 8;
  *(undefined1 *)(puVar4 + 100) = DAT_145eaf490;
  *(uint *)(puVar4 + 0x5a) = uVar3 & 0xffffffde | 10;
  return puVar4;
}


