// SPDX-License-Identifier: MIT
pragma solidity ^0.8.0;

/**
 * @title iL3 Token (iL3)
 * @dev iL3 Token for iL3-MuziK platform
 * Used for streaming payments and artist rewards
 */
contract IL3Token {
    string public name = "iL3 Token";
    string public symbol = "IL3";
    uint8 public decimals = 18;
    uint256 public totalSupply;

    mapping(address => uint256) public balanceOf;
    mapping(address => mapping(address => uint256)) public allowance;

    event Transfer(address indexed from, address indexed to, uint256 value);
    event Approval(address indexed owner, address indexed spender, uint256 value);

    constructor(uint256 initialSupply) {
        totalSupply = initialSupply * 10 ** uint256(decimals);
        balanceOf[msg.sender] = totalSupply;
    }

    function transfer(address _to, uint256 _value) public returns (bool) {
        require(_to != address(0));
        require(balanceOf[msg.sender] >= _value);
        require(balanceOf[_to] + _value >= balanceOf[_to]); // Overflow check

        balanceOf[msg.sender] -= _value;
        balanceOf[_to] += _value;

        emit Transfer(msg.sender, _to, _value);
        return true;
    }

    function approve(address _spender, uint256 _value) public returns (bool) {
        allowance[msg.sender][_spender] = _value;
        emit Approval(msg.sender, _spender, _value);
        return true;
    }

    function transferFrom(
        address _from,
        address _to,
        uint256 _value
    ) public returns (bool) {
        require(_to != address(0));
        require(_value <= balanceOf[_from]);
        require(_value <= allowance[_from][msg.sender]);

        balanceOf[_from] -= _value;
        balanceOf[_to] += _value;
        allowance[_from][msg.sender] -= _value;

        emit Transfer(_from, _to, _value);
        return true;
    }
}

/**
 * @title StreamingRewardDistributor
 * @dev Handles reward distribution for streaming activities
 * - 20% to tax address
 * - 70% to artist
 * - 10% to platform
 */
contract StreamingRewardDistributor {
    IL3Token public il3Token;

    address public taxAddress;
    address public platformAddress;
    address public owner;

    // Constants for distribution percentages
    uint256 public constant TAX_PERCENTAGE = 20; // 20%
    uint256 public constant ARTIST_PERCENTAGE = 70; // 70%
    uint256 public constant PLATFORM_PERCENTAGE = 10; // 10%

    // Track streaming sessions
    struct StreamingSession {
        address user;
        address artist;
        string trackId;
        uint256 ilesSpent;
        uint256 timestamp;
        bool settled;
    }

    // Track artist earnings
    struct ArtistEarnings {
        uint256 totalEarned;
        uint256 totalPaid;
        uint256 pendingAmount;
    }

    mapping(bytes32 => StreamingSession) public sessions;
    mapping(address => ArtistEarnings) public artistEarnings;

    event StreamingSessionCreated(
        bytes32 indexed sessionId,
        address indexed user,
        address indexed artist,
        string trackId,
        uint256 ilesSpent
    );

    event RewardDistributed(
        bytes32 indexed sessionId,
        address indexed artist,
        uint256 artistAmount,
        uint256 taxAmount,
        uint256 platformAmount
    );

    event ArtistWithdrawal(address indexed artist, uint256 amount);

    modifier onlyOwner() {
        require(msg.sender == owner, "Only owner can call this");
        _;
    }

    constructor(
        address _il3TokenAddress,
        address _taxAddress,
        address _platformAddress
    ) {
        il3Token = IL3Token(_il3TokenAddress);
        taxAddress = _taxAddress;
        platformAddress = _platformAddress;
        owner = msg.sender;
    }

    /**
     * @dev Record a streaming session
     * @param _user User who is streaming
     * @param _artist Artist being streamed
     * @param _trackId Track ID being played
     * @param _ilesSpent Amount of iLes spent
     */
    function recordStreamingSession(
        address _user,
        address _artist,
        string memory _trackId,
        uint256 _ilesSpent
    ) public onlyOwner returns (bytes32) {
        require(_user != address(0), "Invalid user address");
        require(_artist != address(0), "Invalid artist address");
        require(_ilesSpent > 0, "iLes spent must be greater than 0");

        bytes32 sessionId = keccak256(
            abi.encodePacked(_user, _artist, _trackId, block.timestamp)
        );

        sessions[sessionId] = StreamingSession({
            user: _user,
            artist: _artist,
            trackId: _trackId,
            ilesSpent: _ilesSpent,
            timestamp: block.timestamp,
            settled: false
        });

        emit StreamingSessionCreated(sessionId, _user, _artist, _trackId, _ilesSpent);

        return sessionId;
    }

    /**
     * @dev Distribute rewards from a streaming session
     * @param _sessionId Session ID to distribute rewards for
     */
    function distributeRewards(bytes32 _sessionId) public onlyOwner {
        StreamingSession storage session = sessions[_sessionId];
        require(!session.settled, "Session already settled");
        require(session.ilesSpent > 0, "Invalid session");

        uint256 totalAmount = session.ilesSpent;

        // Calculate distribution
        uint256 taxAmount = (totalAmount * TAX_PERCENTAGE) / 100;
        uint256 artistAmount = (totalAmount * ARTIST_PERCENTAGE) / 100;
        uint256 platformAmount = (totalAmount * PLATFORM_PERCENTAGE) / 100;

        // Update artist earnings
        artistEarnings[session.artist].totalEarned += artistAmount;
        artistEarnings[session.artist].pendingAmount += artistAmount;

        // Transfer tokens (in production, these would be transferred from user to contracts)
        // For now, we track the distributions

        session.settled = true;

        emit RewardDistributed(
            _sessionId,
            session.artist,
            artistAmount,
            taxAmount,
            platformAmount
        );
    }

    /**
     * @dev Get artist earnings
     * @param _artist Artist address
     */
    function getArtistEarnings(address _artist)
        public
        view
        returns (ArtistEarnings memory)
    {
        return artistEarnings[_artist];
    }

    /**
     * @dev Allow artist to withdraw their earnings
     */
    function withdrawArtistEarnings() public {
        ArtistEarnings storage earnings = artistEarnings[msg.sender];
        require(earnings.pendingAmount > 0, "No pending earnings");

        uint256 amount = earnings.pendingAmount;
        earnings.pendingAmount = 0;
        earnings.totalPaid += amount;

        // Transfer tokens to artist
        require(il3Token.transfer(msg.sender, amount), "Transfer failed");

        emit ArtistWithdrawal(msg.sender, amount);
    }

    /**
     * @dev Update tax address (owner only)
     */
    function setTaxAddress(address _newTaxAddress) public onlyOwner {
        require(_newTaxAddress != address(0), "Invalid address");
        taxAddress = _newTaxAddress;
    }

    /**
     * @dev Update platform address (owner only)
     */
    function setPlatformAddress(address _newPlatformAddress) public onlyOwner {
        require(_newPlatformAddress != address(0), "Invalid address");
        platformAddress = _newPlatformAddress;
    }
}
