pragma solidity ^0.8.20;

import {Context} from "./Context.sol";

abstract contract Governor is Context {
    function castVote() public returns (address) {
        return _msgSender();
    }
}
