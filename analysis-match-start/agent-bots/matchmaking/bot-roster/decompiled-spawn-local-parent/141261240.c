// Requested: 141261240
// Entry: 141261240
// End: 1412612d9
// Status: ok

longlong FUN_141261240(longlong param_1,undefined8 param_2,undefined1 param_3)

{
  int iVar1;
  longlong lVar2;
  longlong lVar3;
  undefined8 uVar4;
  longlong lVar5;
  undefined8 uStack_28;
  undefined8 uStack_20;
  undefined8 uStack_18;
  undefined8 uStack_10;
  
  lVar2 = FUN_14361d840();
  if (lVar2 != 0) {
    lVar3 = FUN_141ad0c00();
    if (((*(int *)(lVar3 + 0x38) <= *(int *)(*(longlong *)(lVar2 + 0x10) + 0x38)) &&
        (*(longlong *)
          (*(longlong *)(*(longlong *)(lVar2 + 0x10) + 0x30) + (longlong)*(int *)(lVar3 + 0x38) * 8)
         == lVar3 + 0x30)) && (lVar2 = FUN_14361e440(param_1,0), lVar2 != 0)) {
      lVar3 = FUN_141acd920();
      if ((*(int *)(lVar3 + 0x38) <= *(int *)(*(longlong *)(lVar2 + 0x10) + 0x38)) &&
         (*(longlong *)
           (*(longlong *)(*(longlong *)(lVar2 + 0x10) + 0x30) + (longlong)*(int *)(lVar3 + 0x38) * 8
           ) == lVar3 + 0x30)) {
        uVar4 = FUN_1415cb6b0(lVar2);
        *(undefined8 *)(param_1 + 200) = uVar4;
        uStack_28 = 0;
        uStack_20 = 0;
        FUN_140813ba0(&uStack_28,8);
        iVar1 = (int)uStack_20 + 8;
        uStack_20 = CONCAT44(uStack_20._4_4_,iVar1);
        if (uStack_20._4_4_ < iVar1) {
          FUN_1408136b0(&uStack_28);
        }
        FUN_141c6cfd0(uStack_28,&UNK_144ae3e98,0x10);
        uStack_18 = 0;
        uStack_10 = 0;
        FUN_140813ba0(&uStack_18,0xf);
        iVar1 = (int)uStack_10 + 0xf;
        uStack_10 = CONCAT44(uStack_10._4_4_,iVar1);
        if (uStack_10._4_4_ < iVar1) {
          FUN_1408136b0(&uStack_18);
        }
        FUN_141c6cfd0(uStack_18,&UNK_144ae3ea8,0x1e);
        lVar3 = FUN_1416162f0(param_1,*(undefined1 *)(lVar2 + 0x570),
                              *(undefined8 *)(*(longlong *)(lVar2 + 0x788) + 0x200),param_3,
                              &uStack_18,&uStack_28,
                              *(undefined8 *)(*(longlong *)(lVar2 + 0x788) + 0x208),param_2);
        if (lVar3 != 0) {
          lVar5 = FUN_141baed60();
          if ((*(int *)(lVar5 + 0x38) <= *(int *)(*(longlong *)(lVar3 + 0x10) + 0x38)) &&
             (*(longlong *)
               (*(longlong *)(*(longlong *)(lVar3 + 0x10) + 0x30) +
               (longlong)*(int *)(lVar5 + 0x38) * 8) == lVar5 + 0x30)) {
            *(undefined8 *)(lVar3 + 0x330) = *(undefined8 *)(param_1 + 200);
            *(longlong *)(lVar3 + 0x328) = lVar2;
            return lVar3;
          }
        }
      }
    }
  }
  return 0;
}

