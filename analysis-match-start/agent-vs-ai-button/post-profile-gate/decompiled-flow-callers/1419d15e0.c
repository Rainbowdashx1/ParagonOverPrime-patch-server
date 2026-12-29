// Entry: 1419d15e0
// Requested addresses: 1419d15e0
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_1419d15e0(longlong param_1)

{
  longlong *plVar1;
  int *piVar2;
  undefined8 *puVar3;
  int iVar4;
  uint uVar5;
  longlong lVar6;
  undefined8 uVar7;
  longlong lVar8;
  uint uVar9;
  undefined8 *puVar10;
  undefined4 auStackX_10 [2];
  undefined4 auStackX_18 [2];
  undefined4 auStackX_20 [2];
  undefined4 in_stack_fffffffffffffde8;
  undefined2 uVar11;
  undefined8 uStack_1d8;
  undefined8 uStack_1d0;
  undefined8 uStack_1c8;
  undefined8 uStack_1c0;
  code **ppcStack_1b8;
  undefined8 uStack_1b0;
  undefined8 uStack_1a8;
  undefined8 *puStack_1a0;
  undefined8 uStack_198;
  longlong lStack_190;
  undefined4 uStack_188;
  undefined8 uStack_180;
  longlong *plStack_178;
  undefined4 uStack_170;
  undefined8 uStack_168;
  longlong *plStack_160;
  undefined4 uStack_158;
  undefined8 *puStack_150;
  undefined8 *puStack_148;
  undefined8 *puStack_140;
  code *apcStack_138 [2];
  undefined8 uStack_128;
  undefined *puStack_118;
  longlong lStack_110;
  code *apcStack_f8 [2];
  undefined8 uStack_e8;
  undefined8 auStack_b8 [2];
  undefined8 uStack_a8;
  undefined8 auStack_78 [2];
  undefined8 uStack_68;
  
  lVar6 = func_0x00014153d070();
  if (*(char *)(lVar6 + 0x237) == '\0') {
    if (*(longlong *)(param_1 + 0x398) != 0) {
      func_0x000141a35380(*(longlong *)(param_1 + 0x398),0);
      FUN_141a39670(*(undefined8 *)(param_1 + 0x348),1);
      uVar7 = FUN_141a0b300(param_1);
      FUN_141a18d50(uVar7);
    }
    uVar7 = func_0x000141445db0(param_1);
    FUN_1414501b0(uVar7);
    lVar6 = func_0x00014153d070(param_1);
    uVar11 = (undefined2)((uint)in_stack_fffffffffffffde8 >> 0x10);
    puVar10 = *(undefined8 **)(lVar6 + 0x278);
    puVar3 = puVar10 + (longlong)*(int *)(lVar6 + 0x280) * 3;
    if (puVar10 != puVar3) {
      uStack_1c8 = 0;
      lVar6 = param_1;
      do {
        ppcStack_1b8 = (code **)&uStack_198;
        uStack_198 = *puVar10;
        lStack_190 = puVar10[1];
        if (lStack_190 != 0) {
          LOCK();
          *(int *)(lStack_190 + 8) = *(int *)(lStack_190 + 8) + 1;
          UNLOCK();
        }
        uStack_188 = *(undefined4 *)(puVar10 + 2);
        lVar6 = FUN_14157d880(param_1,&uStack_198,lVar6,0);
        uVar11 = (undefined2)((uint)in_stack_fffffffffffffde8 >> 0x10);
        puVar10 = puVar10 + 3;
      } while (puVar10 != puVar3);
    }
    lVar6 = func_0x00014153d070(param_1);
    FUN_1419cd470(lVar6 + 0x278,0);
    uStack_128 = 0;
    puStack_118 = &UNK_144501cc0;
    apcStack_138[0] = FUN_1419cb7e0;
    ppcStack_1b8 = apcStack_138;
    lStack_110 = param_1;
    uVar7 = FUN_1414e04a0(param_1);
    FUN_1414f57a0(uVar7,0,apcStack_138);
    lVar6 = func_0x00014153d070(param_1);
    if (*(char *)(lVar6 + 0x238) != '\0') {
      ppcStack_1b8 = apcStack_f8;
      puStack_150 = auStack_b8;
      puStack_148 = auStack_78;
      auStackX_10[0] = 0xffffffff;
      auStackX_18[0] = 0xffffffff;
      auStackX_20[0] = 0xffffffff;
      puStack_140 = &uStack_1b0;
      puStack_1a0 = &uStack_1d8;
      apcStack_f8[0] = (code *)0x0;
      uStack_e8 = 0;
      auStack_b8[0] = 0;
      uStack_a8 = 0;
      auStack_78[0] = 0;
      uStack_68 = 0;
      uStack_1b0 = 0;
      uStack_1a8 = 0;
      uStack_1d8 = 0;
      uStack_1d0 = 0;
      FUN_140813ba0(&uStack_1d8,0x1e);
      iVar4 = (int)uStack_1d0 + 0x1e;
      uStack_1d0 = CONCAT44(uStack_1d0._4_4_,iVar4);
      if (uStack_1d0._4_4_ < iVar4) {
        FUN_1408136b0(&uStack_1d8);
      }
      uVar5 = CONCAT22(uVar11,0x3f);
      FUN_1408b88b0(uStack_1d8,0x1e,&UNK_144be8250,0x1e,uVar5);
      FUN_141a5e500(param_1,3,3,&uStack_1d8,uVar5 & 0xffffff00,&uStack_1b0,auStackX_20,auStackX_18,
                    auStackX_10,auStack_78,auStack_b8,apcStack_f8);
      lVar6 = func_0x00014153d070(param_1);
      *(undefined1 *)(lVar6 + 0x238) = 0;
    }
    FUN_1419e9110(param_1);
    FUN_1419e8ec0(param_1);
    lVar6 = func_0x00014153d070(param_1);
    if (lVar6 != 0) {
      iVar4 = *(int *)(lVar6 + 0xc);
      if (iVar4 < _DAT_1461958d4) {
        uVar9 = iVar4 >> 0x1f & 0xffff;
        uVar5 = iVar4 + uVar9;
        lVar8 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar5 >> 0x10) * 8) +
                (longlong)(int)((uVar5 & 0xffff) - uVar9) * 0x18;
      }
      else {
        lVar8 = 0;
      }
      if (((*(uint *)(lVar8 + 8) >> 0x1d & 1) == 0) && (*(char *)(lVar6 + 0x418) == '\0')) {
        lVar8 = func_0x000140b1c200(lVar6);
        if (*(int *)(lVar8 + 0x168) <= *(int *)(lVar6 + 0x230)) {
          *(undefined1 *)(lVar6 + 0x418) = 1;
          lVar6 = func_0x000140b1c200(lVar6);
          FUN_1419ce450(lVar6 + 0x168,&uStack_168,param_1);
          puStack_1a0 = &uStack_180;
          uStack_180 = uStack_168;
          plStack_178 = plStack_160;
          if (plStack_160 != (longlong *)0x0) {
            LOCK();
            *(int *)(plStack_160 + 1) = (int)plStack_160[1] + 1;
            UNLOCK();
          }
          uStack_170 = uStack_158;
          uStack_1c0 = 0;
          FUN_14157dd20(param_1,&uStack_180,param_1,0,499999);
          if (plStack_160 != (longlong *)0x0) {
            LOCK();
            plVar1 = plStack_160 + 1;
            lVar6 = *plVar1;
            *(int *)plVar1 = (int)*plVar1 + -1;
            UNLOCK();
            if ((int)lVar6 == 1) {
              (**(code **)*plStack_160)(plStack_160);
              LOCK();
              piVar2 = (int *)((longlong)plStack_160 + 0xc);
              iVar4 = *piVar2;
              *piVar2 = *piVar2 + -1;
              UNLOCK();
              if (iVar4 == 1) {
                (**(code **)(*plStack_160 + 8))(plStack_160,1);
              }
            }
          }
        }
      }
    }
  }
  else {
    FUN_1419cf960(param_1);
  }
  return;
}


