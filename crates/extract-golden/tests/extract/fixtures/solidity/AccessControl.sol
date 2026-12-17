pragma solidity ^0.8.20;

abstract contract AccessControl {
    function _checkRole(bytes32 role) internal view virtual {
        _checkRole(role, msg.sender);
    }

    function _checkRole(bytes32 role, address account) internal view virtual {
    }
}
